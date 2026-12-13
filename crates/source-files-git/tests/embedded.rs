use shared::test_support::TempDir;
use source_files_git::{discover_embedded_repo_roots, find_unindexed_ignored_repos};
use source_model::ScanConfig;
use std::fs;

#[test]
fn opting_in_moves_a_clone_from_ignored_repos_to_discovered_roots() {
    let temp = TempDir::new("discover-roots");
    let root = temp.path.as_path();
    for repo in ["vendor-src/lib", "packages/proj-a", "scratch/junk", "node_modules/dep"] {
        fs::create_dir_all(root.join(repo)).unwrap();
        fs::write(root.join(repo).join("a.ts"), "x").unwrap();
        shared::test_repo::git(&root.join(repo), &["init", "-q"]);
    }
    fs::write(root.join(".gitignore"), "/packages/\n/scratch/\nnode_modules/\n").unwrap();
    shared::test_repo::git(root, &["init", "-q"]);
    let config = ScanConfig {
        include_ignored: vec!["packages/".into()],
        ..Default::default()
    };
    let mut roots = discover_embedded_repo_roots(root, &config);
    roots.sort();
    assert_eq!(roots, ["packages/proj-a/", "vendor-src/lib/"]);
    assert_eq!(
        discover_embedded_repo_roots(root, &ScanConfig::default()),
        ["vendor-src/lib/"]
    );

    let mut all = find_unindexed_ignored_repos(root, &ScanConfig::default());
    all.sort();
    assert_eq!(all, ["packages/proj-a/", "scratch/junk/"]);
    assert_eq!(find_unindexed_ignored_repos(root, &config), ["scratch/junk/"]);
}

#[test]
fn listings_require_a_repository() {
    use source_files_git::{
        collect_git_files, discover_embedded_repo_roots_with, is_ignored_by_enclosing_repo,
        list_git_ignored_directories,
    };
    let dir = TempDir::new("listing");
    let vcs = ccvcslib::GitVcs::default();
    let root = &dir.path;
    let mut paths = source_data::UniquePaths::default();
    let mut roots = Vec::new();
    let config = ScanConfig::default();
    assert!(collect_git_files(&vcs, root, "", &mut paths, &mut roots, None, ".idx").is_none());
    assert!(list_git_ignored_directories(&vcs, root).is_empty());
    assert!(!is_ignored_by_enclosing_repo(&vcs, root));
    assert!(discover_embedded_repo_roots_with(&vcs, root, &config).is_empty());
    assert!(find_unindexed_ignored_repos(root, &config).is_empty());
    shared::test_repo::git(root, &["init", "-q"]);
    fs::create_dir(root.join("hidden")).unwrap();
    fs::write(root.join("hidden/a.rs"), "").unwrap();
    fs::write(root.join("lib.rs"), "").unwrap();
    fs::write(root.join(".gitignore"), "hidden/\n").unwrap();
    assert!(list_git_ignored_directories(&vcs, root).contains(&"hidden/".into()));
    assert!(is_ignored_by_enclosing_repo(&vcs, &root.join("hidden")));
    collect_git_files(&vcs, root, "sub/", &mut paths, &mut roots, None, ".idx").unwrap();
    assert!(paths.seen.contains("sub/lib.rs"));
    assert!(!paths.seen.contains("sub/hidden/a.rs"));
    assert!(roots.is_empty());
}
