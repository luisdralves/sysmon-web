use std::{
    collections::HashMap,
    ffi::{OsStr, OsString},
    fs,
    path::Path,
};
use sysinfo::{DiskRefreshKind, Disks};

const ZFS_KSTAT_PATH: &str = "/proc/spl/kstat/zfs";

enum Source {
    Device(OsString),
    Pool(String),
}

struct Group {
    label: String,
    source: Source,
    prev: (u64, u64),
}

pub struct DiskGroups {
    disks: Disks,
    groups: Vec<Group>,
}

fn refresh_kind() -> DiskRefreshKind {
    DiskRefreshKind::nothing().with_io_usage()
}

impl DiskGroups {
    pub fn new() -> Self {
        let disks = Disks::new_with_refreshed_list_specifics(refresh_kind()).unwrap();

        let mut devices: Vec<OsString> = disks
            .iter()
            .filter(|disk| disk.file_system() != "zfs")
            .map(|disk| disk.name().to_os_string())
            .collect();
        devices.sort();
        devices.dedup();

        let device_groups = devices.into_iter().map(|name| Group {
            label: name.to_string_lossy().trim_start_matches("/dev/").to_owned(),
            source: Source::Device(name),
            prev: (0, 0),
        });
        let pool_groups = zfs_pools().into_iter().map(|pool| Group {
            label: pool.clone(),
            prev: read_pool(&pool),
            source: Source::Pool(pool),
        });

        DiskGroups {
            disks,
            groups: device_groups.chain(pool_groups).collect(),
        }
    }

    pub fn labels(&self) -> Vec<String> {
        self.groups.iter().map(|group| group.label.clone()).collect()
    }

    pub fn refresh(&mut self) -> Vec<(u64, u64)> {
        let DiskGroups { disks, groups } = self;
        disks.refresh_specifics(true, refresh_kind());

        let device_usage: HashMap<&OsStr, (u64, u64)> = disks
            .iter()
            .map(|disk| {
                let usage = disk.usage();
                (disk.name(), (usage.read_bytes, usage.written_bytes))
            })
            .collect();

        groups
            .iter_mut()
            .map(|group| match &group.source {
                Source::Device(name) => device_usage
                    .get(name.as_os_str())
                    .copied()
                    .unwrap_or((0, 0)),
                Source::Pool(pool) => {
                    let (read, written) = read_pool(pool);
                    let diff = (
                        read.saturating_sub(group.prev.0),
                        written.saturating_sub(group.prev.1),
                    );
                    group.prev = (read, written);
                    diff
                }
            })
            .collect()
    }
}

fn zfs_pools() -> Vec<String> {
    let Ok(entries) = fs::read_dir(ZFS_KSTAT_PATH) else {
        return Vec::new();
    };

    let mut pools: Vec<String> = entries
        .flatten()
        .filter(|entry| entry.path().is_dir())
        .filter_map(|entry| entry.file_name().into_string().ok())
        .collect();
    pools.sort();
    pools
}

fn read_pool(pool: &str) -> (u64, u64) {
    let Ok(entries) = fs::read_dir(Path::new(ZFS_KSTAT_PATH).join(pool)) else {
        return (0, 0);
    };

    entries
        .flatten()
        .filter(|entry| entry.file_name().to_string_lossy().starts_with("objset-"))
        .filter_map(|entry| fs::read_to_string(entry.path()).ok())
        .fold((0, 0), |(read, written), content| {
            let (mut nread, mut nwritten) = (0, 0);
            for line in content.lines() {
                let mut fields = line.split_whitespace();
                match (fields.next(), fields.nth(1)) {
                    (Some("nread"), Some(value)) => nread = value.parse().unwrap_or(0),
                    (Some("nwritten"), Some(value)) => nwritten = value.parse().unwrap_or(0),
                    _ => {}
                }
            }
            (read + nread, written + nwritten)
        })
}
