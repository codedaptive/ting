use std::fs;
use std::path::Path;

use shared::test_repo::{git, TempDir};
use source_data::ScanSkipStats;
use source_files_discovery::*;
use source_model::ScanConfig;

fn write(root: &Path, rel: &str, body: &str) {
    let path = root.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, body).unwrap();
}

#[test]
fn ignored_tally_git_and_walk_count_the_same_tree_and_keep_included_files() {
    let tree = TempDir::new("ignored-tally-both");
    let parked = TempDir::new("ignored-tally-parked-git");
    let root = &tree.path;
    git(root, &["init", "-q"]);
    write(root, ".gitignore", "*.tmp\nbuild/\n*.log\nthird/\n");
    for path in [
        "flat/a.tmp",
        "flat/b.tmp",
        "build/o.js",
        "build/sub/p.js",
        "top.log",
        "node_modules/x/i.js",
        "dist/out.ts",
        "third/keep/k.ts",
        "third/v.js",
        "src.ts",
    ] {
        write(root, path, "x");
    }
    // Embedded repositories contribute their own ignored file and pruned directory.
    write(root, "libs/inner/.gitignore", "*.tmp\nout/\n");
    for path in [
        "libs/inner/a.ts",
        "libs/inner/x.tmp",
        "libs/inner/out/a.ts",
        "libs/inner/out/sub/b.ts",
    ] {
        write(root, path, "x");
    }
    git(&root.join("libs/inner"), &["init", "-q"]);
    git(root, &["add", "-f", "dist/out.ts"]);
    let config = ScanConfig {
        include: vec!["third/keep/".into()],
        ..Default::default()
    };
    let mut git_stats = ScanSkipStats::default();
    let git_files = scan_directory_with_options(root, &config, None, Some(&mut git_stats));
    fs::rename(root.join(".git"), parked.path.join(".git")).unwrap();
    let mut walk_stats = ScanSkipStats::default();
    let walk_files = scan_directory_with_options(root, &config, None, Some(&mut walk_stats));
    fs::rename(parked.path.join(".git"), root.join(".git")).unwrap();
    assert_eq!(git_stats.ignored_paths, 9, "git count for mixed tree");
    assert_eq!(walk_stats.ignored_paths, 9, "walk count for mixed tree");
    assert_eq!(git_stats.ignored_data, git_stats.ignored_paths);
    assert_eq!(walk_stats.ignored_data, walk_stats.ignored_paths);
    assert!(
        git_files.iter().any(|p| p == "third/keep/k.ts"),
        "git re-admits included file"
    );
    assert!(
        walk_files.iter().any(|p| p == "third/keep/k.ts"),
        "walk re-admits included file"
    );
}

#[test]
fn ignored_tally_git_include_ignored_counts_only_the_unheld_sibling() {
    let tree = TempDir::new("ignored-tally-embedded");
    let root = &tree.path;
    git(root, &["init", "-q"]);
    write(root, ".gitignore", "repos/\n");
    write(root, "repos/a/a.ts", "x");
    write(root, "repos/junk.txt", "x");
    git(&root.join("repos/a"), &["init", "-q"]);
    let config = ScanConfig {
        include_ignored: vec!["repos/a/".into()],
        ..Default::default()
    };
    let mut stats = ScanSkipStats::default();
    let files = scan_directory_with_options(root, &config, None, Some(&mut stats));
    assert!(files.iter().any(|p| p == "repos/a/a.ts"), "embedded repo is held");
    assert_eq!(stats.ignored_paths, 1, "only repos/junk.txt is ignored");
    assert_eq!(stats.ignored_data, stats.ignored_paths);
}
#[cfg(unix)]
#[test]
fn ignored_tally_walk_excludes_index_directories_and_broken_symlinks() {
    use std::os::unix::fs::symlink;

    let tree = TempDir::new("ignored-tally-metadata");
    write(&tree.path, ".gitignore", "*.log\n.ccting*/\n.codegraph*/\n");
    write(&tree.path, ".ccting/x.ts", "x");
    write(&tree.path, ".ccting-wsl/x.ts", "x");
    write(&tree.path, ".codegraph/x.ts", "x");
    write(&tree.path, ".codegraph-wsl/x.ts", "x");
    symlink(tree.path.join("missing"), tree.path.join("broken.log")).unwrap();
    let mut stats = ScanSkipStats::default();
    scan_directory_with_options(&tree.path, &ScanConfig::default(), None, Some(&mut stats));
    assert_eq!(
        stats.ignored_paths, 0,
        "index folders and broken symlink are not counted"
    );
    assert_eq!(stats.ignored_data, stats.ignored_paths);
}
