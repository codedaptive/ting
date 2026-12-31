// codechi:test zit
//! `remove_database_files`: the main file and both sidecars go; missing files are fine.

use super::remove_database_files;
use crate::test_dir::TestDir;

#[test]
fn removes_the_database_and_its_sidecars() {
    let dir = TestDir::new("remove-all");
    for name in ["ccting.db", "ccting.db-wal", "ccting.db-shm", "ccting.db-journal"] {
        std::fs::write(dir.join(name), b"x").expect("write");
    }
    remove_database_files(&dir.join("ccting.db")).expect("remove");
    for name in ["ccting.db", "ccting.db-wal", "ccting.db-shm", "ccting.db-journal"] {
        assert!(!dir.join(name).exists(), "{name} is still there");
    }
}

#[test]
fn a_missing_database_counts_as_removed() {
    let dir = TestDir::new("remove-missing");
    std::fs::write(dir.join("ccting.db-wal"), b"x").expect("write");
    remove_database_files(&dir.join("ccting.db")).expect("remove");
    assert!(!dir.join("ccting.db-wal").exists());
}

#[test]
fn a_main_file_that_cannot_be_removed_is_an_error() {
    // A folder where the file should be: removing it as a file fails, and that failure is reported.
    let dir = TestDir::new("remove-dir");
    std::fs::create_dir(dir.join("ccting.db")).expect("mkdir");
    assert!(remove_database_files(&dir.join("ccting.db")).is_err());
}
