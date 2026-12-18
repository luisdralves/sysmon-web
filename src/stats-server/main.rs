use axum::{
    body::Bytes, extract::State, http::header, response::IntoResponse, routing::get, Router,
};
use serde_json::json;
use std::{
    sync::{Arc, Mutex},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use sysinfo::{
    Components, CpuRefreshKind, Gpus, MemoryRefreshKind, Motherboard, Networks, Product,
    RefreshKind, System,
};

use crate::disks::DiskStats;

mod disks;

#[derive(serde::Serialize)]
struct HistorySlice {
    cpu: Vec<f32>,
    mem: (u64, u64),
    net: (u64, u64),
    disks: (u64, u64),
    temps: Vec<Option<f32>>,
    gpu: Vec<Option<f32>>,
    gpu_mem: Vec<Option<u64>>,
    timestamp: u128,
}

/// Pre-serialised responses, replaced wholesale after each sample so handlers only hold the
/// lock long enough to bump a refcount.
struct Snapshot {
    history: Bytes,
    latest: Bytes,
}

#[derive(Clone)]
struct AppState {
    static_json: Bytes,
    snapshot: Arc<Mutex<Snapshot>>,
}

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    let refresh_interval = std::env::var("SERVER_REFRESH_INTERVAL")
        .unwrap()
        .parse::<u64>()
        .unwrap();
    let steps = std::env::var("SERVER_STEPS")
        .unwrap()
        .parse::<u64>()
        .unwrap();
    let port = std::env::var("SERVER_PORT").unwrap();

    let snapshot = Arc::new(Mutex::new(Snapshot {
        history: Bytes::from_static(b"[]"),
        latest: Bytes::from_static(b"null"),
    }));
    let (static_json_tx, static_json_rx) = tokio::sync::oneshot::channel();

    // Update system usage in the background. `Gpus` isn't `Send`, so every sysinfo handle lives on
    // this thread, and the static info is built from those same handles so its component and GPU
    // lists line up with the sampled values.
    let sampler_snapshot = snapshot.clone();
    tokio::task::spawn_blocking(move || {
        let mut sys = System::new_with_specifics(
            RefreshKind::nothing()
                .with_cpu(CpuRefreshKind::everything())
                .with_memory(MemoryRefreshKind::everything()),
        )
        .unwrap();
        let mut components = Components::new_with_refreshed_list().ok();
        let mut networks = Networks::new_with_refreshed_list().unwrap();
        let mut gpus = Gpus::new_with_refreshed_list().ok();

        static_json_tx
            .send(static_sysinfo_json(
                &sys,
                components.as_ref(),
                gpus.as_ref(),
                &networks,
            ))
            .unwrap();

        let mut disk_stats = DiskStats::new();
        let mut prev_sample_instant = Instant::now();
        let mut history: Vec<HistorySlice> = Vec::new();

        loop {
            sys.refresh_cpu_usage();
            sys.refresh_memory();
            if let Some(components) = components.as_mut() {
                components.refresh(false);
            }
            networks.refresh(true);
            let (disks_read, disks_write) = disk_stats.refresh();
            if let Some(gpus) = gpus.as_mut() {
                gpus.refresh(false);
            }

            let now = Instant::now();
            let elapsed_secs = now.duration_since(prev_sample_instant).as_secs_f64();
            prev_sample_instant = now;

            let cpu_usage: Vec<_> = sys.cpus().iter().map(|cpu| cpu.usage()).collect();
            let mem_usage = sys.used_memory();
            let swap_usage = sys.used_swap();
            let temps: Vec<_> = components
                .iter()
                .flatten()
                .map(|component| component.temperature())
                .collect();
            let (gpu_usage, gpu_mem): (Vec<_>, Vec<_>) = gpus
                .iter()
                .flatten()
                .map(|gpu| (gpu.usage(), gpu.used_memory()))
                .unzip();
            let (net_down, net_up) =
                networks
                    .iter()
                    .fold((0u64, 0u64), |(down, up), (_name, network)| {
                        (down + network.received(), up + network.transmitted())
                    });
            let net_down = (net_down as f64 / elapsed_secs) as u64;
            let net_up = (net_up as f64 / elapsed_secs) as u64;

            let disks_read = (disks_read as f64 / elapsed_secs) as u64;
            let disks_write = (disks_write as f64 / elapsed_secs) as u64;

            let current_time = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_millis();

            // Find the index of the first element within the last 60 seconds
            let first_index_to_keep = match history.iter().position(|item| {
                item.timestamp >= current_time - (steps * refresh_interval) as u128
            }) {
                Some(index) => index,
                None => 0,
            };

            // Remove elements before the first index to keep
            history.drain(..first_index_to_keep);
            let slice = HistorySlice {
                cpu: cpu_usage,
                mem: (mem_usage, swap_usage),
                net: (net_down, net_up),
                disks: (disks_read, disks_write),
                temps,
                gpu: gpu_usage,
                gpu_mem,
                timestamp: current_time,
            };
            let latest = Bytes::from(serde_json::to_vec(&slice).unwrap());
            history.push(slice);

            let next = Snapshot {
                history: Bytes::from(serde_json::to_vec(&history).unwrap()),
                latest,
            };
            *sampler_snapshot.lock().unwrap() = next;

            std::thread::sleep(Duration::from_millis(refresh_interval));
        }
    });

    let router = Router::new()
        .route("/api/static", get(static_sysinfo_get))
        .route("/api/history", get(history_sysinfo_get))
        .route("/api/dynamic", get(dynamic_sysinfo_get))
        .with_state(AppState {
            static_json: static_json_rx.await.unwrap(),
            snapshot,
        });

    let listener = tokio::net::TcpListener::bind(format!("0.0.0.0:{port}"))
        .await
        .unwrap();
    println!("Listening on {}", listener.local_addr().unwrap());

    axum::serve(listener, router).await.unwrap();
}

fn json_response(body: Bytes) -> impl IntoResponse {
    (
        [
            (header::ORIGIN, "*"),
            (header::ACCESS_CONTROL_ALLOW_ORIGIN, "*"),
            (header::CONTENT_TYPE, "application/json"),
        ],
        body,
    )
}

#[axum::debug_handler]
async fn dynamic_sysinfo_get(State(state): State<AppState>) -> impl IntoResponse {
    let body = state.snapshot.lock().unwrap().latest.clone();
    json_response(body)
}

#[axum::debug_handler]
async fn history_sysinfo_get(State(state): State<AppState>) -> impl IntoResponse {
    let body = state.snapshot.lock().unwrap().history.clone();
    json_response(body)
}

async fn static_sysinfo_get(State(state): State<AppState>) -> impl IntoResponse {
    json_response(state.static_json)
}

fn static_sysinfo_json(
    sys: &System,
    components: Option<&Components>,
    gpus: Option<&Gpus>,
    networks: &Networks,
) -> Bytes {
    let motherboard = Motherboard::new().ok();
    let cpus = sys.cpus();

    let net_link_speed = networks
        .values()
        .filter_map(|network| {
            let down = network.receive_link_speed().filter(|speed| *speed > 0)?;
            let up = network.transmit_link_speed().filter(|speed| *speed > 0)?;
            let traffic = network.total_received() + network.total_transmitted();
            Some((traffic, (down / 8, up / 8)))
        })
        .max_by_key(|(traffic, _)| *traffic)
        .map(|(_, speeds)| speeds);

    json!({
        "boot_time": System::boot_time().ok(),
        "name": System::name().ok(),
        "kernel_version": System::kernel_version().ok(),
        "os_version": System::os_version().ok(),
        "host_name": System::host_name().ok(),
        "product": {
            "vendor": Product::vendor_name().ok(),
            "name": Product::name().ok(),
        },
        "motherboard": {
            "vendor": motherboard.as_ref().and_then(|motherboard| motherboard.vendor_name()),
            "name": motherboard.as_ref().and_then(|motherboard| motherboard.name()),
        },
        "total_memory": sys.total_memory(),
        "total_swap": sys.total_swap(),
        "net_link_speed": net_link_speed,
        "cpu": {
            "name": cpus[0].name(),
            "vendor_id": cpus[0].vendor_id(),
            "brand": cpus[0].brand(),
            "cores": System::physical_core_count().ok(),
            "threads": cpus.len(),
        },
        "gpus": gpus
        .into_iter()
        .flatten()
        .map(|gpu| json!({
            "vendor": gpu.vendor(),
            "model": gpu.model(),
            "total_memory": gpu.total_memory(),
        }))
        .collect::<Vec<_>>(),
        "components": components
        .into_iter()
        .flatten()
        .map(|component| component.label())
        .collect::<Vec<_>>()
    })
    .to_string()
    .into()
}
