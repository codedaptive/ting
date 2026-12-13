use shared::test_support::TempDir;
use shared_paths::sensitive_path::unsafe_index_root_reason;
#[cfg(unix)]
use std::path::Path;

#[test]
fn refuses_root_home_and_parent_but_not_a_project_or_prefix_sibling() {
    let tmp = TempDir::new("unsafe-index-root");
    let home = tmp.join("home");
    std::fs::create_dir_all(home.join("project")).unwrap();
    #[cfg(unix)]
    assert_eq!(
        unsafe_index_root_reason(Path::new("/"), Some(&home)),
        Some("the filesystem root")
    );
    assert_eq!(
        unsafe_index_root_reason(&home, Some(&home)),
        Some("your home directory")
    );
    assert_eq!(
        unsafe_index_root_reason(home.parent().unwrap(), Some(&home)),
        Some("a parent of your home directory")
    );
    assert_eq!(unsafe_index_root_reason(&home.join("project"), Some(&home)), None);
    assert_eq!(
        unsafe_index_root_reason(&home.with_extension("sibling"), Some(&home)),
        None
    );
}

#[cfg(unix)]
#[test]
fn resolves_symlinks_and_missing_paths_and_folds_home_case_on_mac() {
    let tmp = TempDir::new("unsafe-index-link");
    let home = tmp.join("home");
    std::fs::create_dir_all(&home).unwrap();
    let link = tmp.join("link");
    std::os::unix::fs::symlink(&home, &link).unwrap();
    assert_eq!(
        unsafe_index_root_reason(&link, Some(&home)),
        Some("your home directory")
    );
    assert_eq!(unsafe_index_root_reason(&home.join("missing"), Some(&home)), None);
    #[cfg(target_os = "macos")]
    assert_eq!(
        unsafe_index_root_reason(Path::new(&home.to_string_lossy().to_uppercase()), Some(&home)),
        Some("your home directory")
    );
}

#[test]
fn lexical_resolution_preserves_links_and_stops_at_the_root() {
    use shared_paths::resolve_path;
    let tmp = TempDir::new("resolve");
    let root = tmp.path.ancestors().last().unwrap();
    assert_eq!(resolve_path(root, "../a/./b/../c".as_ref()), root.join("a/c"));
    assert_eq!(resolve_path(&tmp.path, root), root);
    #[cfg(unix)]
    {
        std::fs::create_dir_all(tmp.join("a/target")).unwrap();
        std::os::unix::fs::symlink(tmp.join("a/target"), tmp.join("link")).unwrap();
        assert_eq!(resolve_path(&tmp.path, "link/..".as_ref()), tmp.path);
        assert_eq!(shared_paths::canonical_path(&tmp.join("link/..")), tmp.join("a"));
    }
}
