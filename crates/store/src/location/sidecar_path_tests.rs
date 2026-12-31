// codechi:test zut
//! `sidecar_path`: SQLite's names for the WAL files.

use std::path::Path;

use super::sidecar_path::sidecar_path;

#[test]
fn appends_the_suffix_to_the_file_name() {
    let db = Path::new("/p/.ccting/ccting.db");
    assert_eq!(
        sidecar_path(db, "-wal"),
        Path::new("/p/.ccting/ccting.db-wal")
    );
    assert_eq!(
        sidecar_path(db, "-shm"),
        Path::new("/p/.ccting/ccting.db-shm")
    );
}
