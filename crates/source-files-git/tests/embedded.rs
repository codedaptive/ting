use shared::test_support::TempDir;
use source_files_git::{discover_embedded_repo_roots, find_unindexed_ignored_repos};
use source_files_paths::ScanConfig;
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
    let config = ScanConfig { include_ignored: vec!["packages/".into()], ..Default::default() };
    let mut roots = discover_embedded_repo_roots(root, &config);
    roots.sort();
    assert_eq!(roots, ["packages/proj-a/", "vendor-src/lib/"]);
    assert_eq!(discover_embedded_repo_roots(root, &ScanConfig::default()), ["vendor-src/lib/"]);

    let mut all = find_unindexed_ignored_repos(root, &ScanConfig::default());
    all.sort();
    assert_eq!(all, ["packages/proj-a/", "scratch/junk/"]);
    assert_eq!(find_unindexed_ignored_repos(root, &config), ["scratch/junk/"]);
}
