use persistence_kit::StorageError;
use std::path::Path;
use store_kit::{kit_error, kit_refused_foreign_file, kit_storage, wsl, StoreError};

fn backend(text: &str) -> StorageError {
    StorageError::BackendError { underlying: text.into() }
}

#[test]
fn driver_categories() {
    let path = Path::new("/local/index");
    let busy = kit_error(backend("write: database is locked"), path);
    assert!(busy.is_busy());
    assert!(!busy.is_not_a_database());
    let bad = kit_error(backend("read: file is not a database"), path);
    assert!(!bad.is_busy());
    assert!(bad.is_not_a_database());
    assert!(!StoreError::ReadOnly.is_not_a_database());
    assert!(!wsl::is_wsl_windows_drive(path));
    assert!(matches!(kit_error(backend("disk I/O error"), path), StoreError::Kit(_)));
    let drive = Path::new("/mnt/c/repo/.ccting/index.db");
    let err = kit_error(backend("disk I/O error"), drive);
    assert_eq!(matches!(err, StoreError::Wsl(_)), wsl::is_wsl_windows_drive(drive));
    let message =
        wsl::WslSharedIndexError { reason: "disk error".into(), data_dir: drive.parent().unwrap().into() }.to_string();
    assert!(message.contains("disk error") && message.contains("CCTING_DIR") && message.contains("/mnt/c/repo"));
}

#[test]
fn key_refusal_needs_a_readable_nonempty_file() {
    let dir = std::env::temp_dir().join(format!("ting-kit-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let path = dir.join("foreign");
    let key = backend("estate key required");
    assert!(!kit_refused_foreign_file(&key, &dir));
    assert!(!kit_refused_foreign_file(&key, &path));
    std::fs::write(&path, []).unwrap();
    assert!(!kit_refused_foreign_file(&key, &path));
    std::fs::write(&path, b"foreign").unwrap();
    assert!(kit_refused_foreign_file(&key, &path));
    assert!(kit_refused_foreign_file(&backend("install key"), &path));
    assert!(!kit_refused_foreign_file(&backend("locked"), &path));
    let storage = kit_storage(&dir.join("index.db"), 1.0).unwrap();
    assert_eq!(storage.pragma_i64("cache_size").unwrap(), -262_144);
    drop(storage);
    std::fs::remove_dir_all(dir).unwrap();
}

#[cfg(unix)]
#[test]
fn invalid_paths_fail_before_opening() {
    use std::{ffi::OsStr, os::unix::ffi::OsStrExt};
    let path = Path::new(OsStr::from_bytes(b"\xff"));
    assert!(matches!(kit_storage(path, 1.0), Err(StoreError::InvalidPath { path: p }) if p == path));
}
