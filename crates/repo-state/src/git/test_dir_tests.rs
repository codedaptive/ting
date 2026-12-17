// codechi:test rit
//! `TestDir` exists while held, reads as its path, and is gone after.

use std::path::Path;

use super::temp_dir;

#[test]
fn the_folder_exists_while_held_derefs_to_its_path_and_is_removed_on_drop() {
    let path = {
        let dir = temp_dir("test-dir");
        std::fs::write(dir.join("a.txt"), "x").unwrap();
        let as_path: &Path = &dir;
        assert!(as_path.is_dir() && dir.join("a.txt").is_file());
        let name = as_path.file_name().unwrap().to_string_lossy().into_owned();
        assert!(name.starts_with("tessera-sync-unit-test-dir-"), "{name}");
        as_path.to_path_buf()
    };
    // Own this test's path independently so an assertion failure in a leak regression still cleans its fixture.
    let _cleanup = ::shared::test_support::TempDir { path: path.clone() };
    assert!(!path.exists());
}

#[test]
fn the_folder_is_removed_when_its_test_panics() {
    let (send, take) = std::sync::mpsc::channel();
    let outcome = std::panic::catch_unwind(move || {
        let dir = temp_dir("test-dir-panic");
        send.send(dir.to_path_buf()).unwrap();
        panic!("the test fails");
    });
    assert!(outcome.is_err());
    let path = take.recv().unwrap();
    let _cleanup = ::shared::test_support::TempDir { path: path.clone() };
    assert!(!path.exists());
}
