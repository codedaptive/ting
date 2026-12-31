// codechi:test rit
use std::io::Read;

use persistence_kit::Storage;

use super::search_schema::search_schema;
use super::sidecar_storage::sidecar_storage;
use ::shared::test_support::TempDir;

/// SQLite's file format versions (header bytes 18 and 19): 2 and 2 mean WAL.
fn header_versions(path: &std::path::Path) -> [u8; 2] {
    let mut header = [0u8; 20];
    std::fs::File::open(path)
        .unwrap()
        .read_exact(&mut header)
        .unwrap();
    [header[18], header[19]]
}

#[test]
fn a_new_file_is_created_in_wal_mode() {
    let dir = TempDir::new("sidecar-storage");
    let path = dir.join("s.db");
    let storage = sidecar_storage(&path, 1.0).unwrap();
    storage.open(&search_schema()).unwrap();
    drop(storage);
    assert_eq!(header_versions(&path), [2, 2]);
}

#[cfg(unix)]
#[test]
fn a_path_that_is_not_utf8_is_an_error() {
    use std::os::unix::ffi::OsStrExt;
    let path = std::path::Path::new(std::ffi::OsStr::from_bytes(b"/tmp/\xff.db"));
    let Err(err) = sidecar_storage(path, 1.0) else {
        panic!("a path that is not UTF-8 opened");
    };
    assert!(err.contains("not UTF-8"), "{err}");
}
