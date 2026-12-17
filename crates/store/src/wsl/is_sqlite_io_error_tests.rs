// codechi:test zut
//! `is_sqlite_io_error`: the fork's wsl-shared-index `isSqliteIoError` message cases, on Kit errors.

use persistence_kit::StorageError;

use super::is_sqlite_io_error::is_sqlite_io_error;

fn backend(underlying: &str) -> StorageError {
    StorageError::BackendError {
        underlying: underlying.to_string(),
    }
}

#[test]
fn matches_the_io_message_in_any_case_and_behind_the_kits_prefix() {
    assert!(is_sqlite_io_error(&backend("disk I/O error")));
    assert!(is_sqlite_io_error(&backend(
        "sqlite pragmas: Disk I/O Error"
    )));
}

#[test]
fn does_not_match_other_failures() {
    assert!(!is_sqlite_io_error(&backend("database is locked")));
    assert!(!is_sqlite_io_error(&StorageError::DuplicateKey {
        table: "nodes".into(),
        key: "(unique constraint)".into(),
    }));
}
