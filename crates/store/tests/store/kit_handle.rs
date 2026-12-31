use std::ffi::OsString;
use std::path::{Path, PathBuf};

use persistence_kit::{BackendConfiguration, EstateConfiguration, RowKey, SqliteStorage};

pub(crate) fn kit(path: &Path) -> SqliteStorage {
    kit_with_busy_timeout(path, 5.0)
}

pub(crate) fn kit_with_busy_timeout(path: &Path, busy_timeout_secs: f64) -> SqliteStorage {
    SqliteStorage::new(EstateConfiguration::new(
        RowKey::nil(),
        BackendConfiguration::Sqlite {
            path: path.to_str().unwrap().to_string(),
            busy_timeout_secs,
        },
    )).unwrap()
}

pub(crate) fn shm_path(path: &Path) -> PathBuf {
    let mut name = OsString::from(path);
    name.push("-shm");
    PathBuf::from(name)
}

#[cfg(windows)]
pub(crate) fn snapshot(path: &Path) -> (std::collections::BTreeSet<OsString>, Vec<u8>, Vec<u8>, u64) {
    let names = std::fs::read_dir(path.parent().unwrap()).unwrap()
        .map(|entry| entry.unwrap().file_name()).collect();
    let mut wal = OsString::from(path);
    wal.push("-wal");
    (names, std::fs::read(path).unwrap(), std::fs::read(wal).unwrap(),
        std::fs::metadata(shm_path(path)).unwrap().len())
}
