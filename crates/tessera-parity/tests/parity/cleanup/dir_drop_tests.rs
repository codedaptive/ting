//! With no registered processes, TestDir removes its folder on normal drop and unwind without following links inside it.
//! These assertions cover removal and preservation of a linked target outside the owned folder;
//! guard_regressions.rs covers process exit proof and retention when a stop is unproved.
use std::fs;
use std::os::unix::fs::symlink;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::PathBuf;

use crate::test_dir::TestDir;

fn cleanup_drop_removes_the_folder_and_everything_in_it() {
    let dir = TestDir::new("cleanup-drop");
    dir.write("nested/deeper/file.txt", "x\n");
    let path = dir.path.clone();
    drop(dir);
    assert!(!path.exists(), "{} survived its TestDir", path.display());
}

fn cleanup_a_panic_unwinding_past_a_test_removes_its_folder() {
    let mut made = PathBuf::new();
    let outcome = catch_unwind(AssertUnwindSafe(|| {
        let dir = TestDir::new("cleanup-unwind");
        dir.write("half-done.txt", "x\n");
        made = dir.path.clone();
        panic!("the test fails here");
    }));
    assert!(outcome.is_err(), "the test body did not panic");
    assert!(!made.exists(), "{} survived the unwind", made.display());
}

fn cleanup_dropping_a_folder_does_not_touch_what_a_link_inside_it_points_to() {
    let outside = TestDir::new("cleanup-link-outside");
    outside.write("keep.txt", "not the folder's\n");
    let dir = TestDir::new("cleanup-link");
    symlink(&outside.path, dir.path.join("out")).unwrap();
    symlink(dir.path.join("nowhere"), dir.path.join("dangling")).unwrap();
    let path = dir.path.clone();
    drop(dir);
    assert!(!path.exists(), "{} survived its TestDir", path.display());
    assert_eq!(
        fs::read_to_string(outside.path.join("keep.txt")).unwrap(),
        "not the folder's\n"
    );
}

case_table! {
    cleanup_drop_removes_the_folder_and_everything_in_it,
    cleanup_a_panic_unwinding_past_a_test_removes_its_folder,
    cleanup_dropping_a_folder_does_not_touch_what_a_link_inside_it_points_to,
}
