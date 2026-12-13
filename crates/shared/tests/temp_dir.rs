use shared::test_support::TempDir;
use std::path::Path;

#[test]
fn child_borrows_a_path_and_drop_removes_the_owned_parent() {
    let dir = TempDir::new("owned");
    let second = TempDir::new("owned");
    assert_ne!(dir.path, second.path);
    let parent = dir.path.clone();
    let child = dir.join("project");
    std::fs::create_dir(&child).unwrap();
    let dir = dir.subdir("project");
    let borrowed: &Path = dir.as_ref();
    assert_eq!(borrowed, child);
    assert!(dir.is_dir());
    drop(dir);
    assert!(!parent.exists());
    assert!(second.is_dir());
}
