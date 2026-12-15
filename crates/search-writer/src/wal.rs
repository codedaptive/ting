//! Fold the building store before closing it, then check the WAL before publishing.

use persistence_kit::Storage;
use std::path::Path;
use store_wal::checkpoint_wal_only;

pub(super) fn fold_wal(storage: &dyn Storage) {
    // The store adapter attempts the Kit's checkpoint and stops before VACUUM.
    // Ignore the result: preflight can refuse before TRUNCATE, and the checkpoint can fail or be busy.
    // The post-close WAL stat decides whether the main file can be renamed.
    let _ = checkpoint_wal_only(storage);
}

pub(super) fn check_wal(building: &Path) -> Result<(), String> {
    let mut name = building.as_os_str().to_owned();
    name.push("-wal");
    let wal = std::path::PathBuf::from(name);
    match std::fs::metadata(&wal) {
        Ok(metadata) if metadata.len() > 0 => Err(format!(
            "search sidecar: {} contains {} bytes after closing the build",
            wal.display(),
            metadata.len()
        )),
        Ok(_) => Ok(()),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(err) => Err(format!(
            "search sidecar: cannot stat {}: {err}",
            wal.display()
        )),
    }
}
