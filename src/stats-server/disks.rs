use std::{collections::HashSet, fs};
use sysinfo::{DiskRefreshKind, Disks};

const ZFS_KSTAT_PATH: &str = "/proc/spl/kstat/zfs";

pub struct DiskStats {
    disks: Disks,
    zfs_prev: (u64, u64),
}

fn refresh_kind() -> DiskRefreshKind {
    DiskRefreshKind::nothing().with_io_usage()
}

impl DiskStats {
    pub fn new() -> Self {
        DiskStats {
            disks: Disks::new_with_refreshed_list_specifics(refresh_kind()).unwrap(),
            zfs_prev: read_zfs(),
        }
    }

    pub fn refresh(&mut self) -> (u64, u64) {
        self.disks.refresh_specifics(true, refresh_kind());

        let mut seen_devices = HashSet::new();
        let (read, written) = self
            .disks
            .iter()
            .filter(|disk| seen_devices.insert(disk.name()))
            .fold((0, 0), |(read, written), disk| {
                let usage = disk.usage();
                (read + usage.read_bytes, written + usage.written_bytes)
            });

        let zfs = read_zfs();
        let zfs_read = zfs.0.saturating_sub(self.zfs_prev.0);
        let zfs_written = zfs.1.saturating_sub(self.zfs_prev.1);
        self.zfs_prev = zfs;

        (read + zfs_read, written + zfs_written)
    }
}

fn read_zfs() -> (u64, u64) {
    let Ok(pools) = fs::read_dir(ZFS_KSTAT_PATH) else {
        return (0, 0);
    };

    pools
        .flatten()
        .filter(|pool| pool.path().is_dir())
        .filter_map(|pool| fs::read_dir(pool.path()).ok())
        .flat_map(|objsets| objsets.flatten())
        .filter(|objset| objset.file_name().to_string_lossy().starts_with("objset-"))
        .filter_map(|objset| fs::read_to_string(objset.path()).ok())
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
