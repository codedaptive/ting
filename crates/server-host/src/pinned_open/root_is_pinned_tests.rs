// codechi:test rit
use ::shared::test_repo::TempDir;
use builder::registry::{pin_project, record_path, register_project, unpin_project, RegisterOptions};

use super::root_is_pinned;

#[test]
fn rit_pinned_root_is_pinned_until_unpinned() {
    let dir = TempDir::new("root-is-pinned");
    let state = dir.join("state");
    let root = dir.join("root");
    std::fs::create_dir_all(&root).unwrap();
    pin_project(&state, &root).unwrap();
    assert!(root_is_pinned(&state, &root));
    unpin_project(&state, &root).unwrap();
    assert!(!root_is_pinned(&state, &root));
}

#[test]
fn rit_registered_but_unpinned_root_is_not_pinned() {
    let dir = TempDir::new("root-registered-only");
    let state = dir.join("state");
    let root = dir.join("root");
    std::fs::create_dir_all(&root).unwrap();
    register_project(&state, &root, &RegisterOptions::default()).unwrap();
    assert!(!root_is_pinned(&state, &root));
}

#[test]
fn rit_absent_registry_is_not_pinned() {
    let dir = TempDir::new("root-pinned-absent");
    assert!(!root_is_pinned(&dir.join("state"), &dir.join("root")));
}

#[test]
fn rit_unreadable_record_is_not_pinned() {
    let dir = TempDir::new("root-pinned-unreadable");
    let state = dir.join("state");
    let root = dir.join("root");
    std::fs::create_dir_all(&root).unwrap();
    pin_project(&state, &root).unwrap();
    std::fs::write(record_path(&state, &root.to_string_lossy()), "{ not json").unwrap();
    assert!(!root_is_pinned(&state, &root));
}
