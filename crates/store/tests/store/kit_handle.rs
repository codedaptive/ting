use std::ffi::OsString;
use std::path::{Path, PathBuf};

use persistence_kit::{BackendConfiguration, EstateConfiguration, RowKey, SqliteStorage};

pub(crate) fn kit(path: &Path) -> SqliteStorage {
    SqliteStorage::new(EstateConfiguration::new(
        RowKey::nil(),
        BackendConfiguration::Sqlite {
            path: path.to_str().unwrap().to_string(),
            busy_timeout_secs: 5.0,
        },
    )).unwrap()
}

pub(crate) fn shm_path(path: &Path) -> PathBuf {
    let mut name = OsString::from(path);
    name.push("-shm");
    PathBuf::from(name)
}
