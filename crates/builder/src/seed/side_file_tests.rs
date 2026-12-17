// codechi:test rit
use super::side_file::side_file;
use ::store::location::{DATABASE_FILENAME, DEFAULT_INDEX_DIR};
use std::path::Path;

#[test]
fn appends_the_suffix_to_the_file_name() {
    let dir = Path::new("/work/tree").join(DEFAULT_INDEX_DIR);
    let db = dir.join(DATABASE_FILENAME);
    assert_eq!(side_file(&db, "-wal"), dir.join(format!("{DATABASE_FILENAME}-wal")));
    assert_eq!(side_file(&db, "-shm"), dir.join(format!("{DATABASE_FILENAME}-shm")));
    assert_eq!(side_file(&db, "-journal"), dir.join(format!("{DATABASE_FILENAME}-journal")));
}
