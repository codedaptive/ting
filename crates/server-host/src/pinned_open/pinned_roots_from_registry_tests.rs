// codechi:test rit
use ::shared::test_repo::TempDir;
use builder::registry::{pin_project, register_project, registry_dir, unpin_project, RegisterOptions};
use std::path::PathBuf;

use super::pinned_roots_from_registry;

fn roots(dir: &TempDir, names: &[&str]) -> Vec<PathBuf> {
    names
        .iter()
        .map(|name| {
            let root = dir.join(name);
            std::fs::create_dir_all(&root).unwrap();
            root
        })
        .collect()
}

#[test]
fn rit_lists_only_pinned_roots_and_drops_an_unpinned_one() {
    let dir = TempDir::new("pinned-roots-registry");
    let state = dir.join("state");
    let r = roots(&dir, &["a", "b", "c"]);
    pin_project(&state, &r[2]).unwrap();
    register_project(&state, &r[1], &RegisterOptions::default()).unwrap();
    pin_project(&state, &r[0]).unwrap();
    assert_eq!(pinned_roots_from_registry(&state), vec![dir.join("a"), dir.join("c")]);
    unpin_project(&state, &r[0]).unwrap();
    assert_eq!(pinned_roots_from_registry(&state), vec![dir.join("c")]);
}

#[test]
fn rit_absent_registry_lists_no_roots() {
    let dir = TempDir::new("pinned-roots-absent");
    assert!(pinned_roots_from_registry(&dir.join("state")).is_empty());
}

#[test]
fn rit_unreadable_registry_lists_no_roots() {
    let dir = TempDir::new("pinned-roots-unreadable");
    let state = dir.join("state");
    std::fs::create_dir_all(&state).unwrap();
    std::fs::write(registry_dir(&state), "not a directory").unwrap();
    assert!(pinned_roots_from_registry(&state).is_empty());
}
