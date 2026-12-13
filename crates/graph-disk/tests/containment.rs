use graph_disk::path_within_root;
use shared::test_support::TempDir;
use std::fs;

#[test]
fn inside_paths_resolve_and_escapes_do_not() {
    let temp = TempDir::new("path-within-root");
    let dir = temp.path.as_path();
    fs::create_dir_all(dir.join("a")).unwrap();
    fs::write(dir.join("a/x.go"), "package a\n").unwrap();
    let name = dir.file_name().unwrap().to_str().unwrap().to_string();
    assert!(path_within_root(dir, "a/x.go").is_some());
    assert!(path_within_root(dir, "./a/../a/x.go").is_some());
    // An absolute path inside the root, and one that leaves and re-enters it, are inside (`path.resolve`).
    assert!(path_within_root(dir, dir.join("a/x.go").to_str().unwrap()).is_some());
    assert!(path_within_root(dir, &format!("a/../../{name}/a/x.go")).is_some());
    assert!(path_within_root(dir, "../x.go").is_none());
    assert!(path_within_root(dir, "/etc/hosts").is_none());
    assert!(path_within_root(dir, "a/missing.go").is_none());
}
