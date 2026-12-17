// codechi:test rit
use std::fs;
use std::path::Path;

use shared::test_repo::{git, TempDir};
use source_files::{scan_directory_with_options, ScanConfig, ScanSkipStats};

fn write(root: &Path, rel: &str, body: &str) {
    let path = root.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, body).unwrap();
}

#[test]
fn ignored_tally_walk_counts_files_and_pruned_directories() {
    let cases: &[(&str, &str, &[&str], usize)] = &[
        ("file", "*.log\n", &["top.log", "a.ts"], 1),
        ("folder", "build/\n", &["build/a.js", "build/sub/b.js"], 1),
        ("nothing ignored", "", &["a.ts", "src/b.rs", "README.md"], 0),
    ];
    for (name, ignore, paths, expected) in cases {
        let tree = TempDir::new("ignored-tally-walk");
        write(&tree.path, ".gitignore", ignore);
        for path in *paths {
            write(&tree.path, path, "x");
        }
        let mut stats = ScanSkipStats::default();
        scan_directory_with_options(&tree.path, &ScanConfig::default(), None, Some(&mut stats));
        assert_eq!(stats.ignored_paths, *expected, "walk: {name}");
        assert_eq!(stats.ignored_data, stats.ignored_paths, "walk: {name}");
    }
}

#[test]
fn ignored_tally_git_counts_ignored_and_project_excluded_paths() {
    let tree = TempDir::new("ignored-tally-git");
    let root = &tree.path;
    git(root, &["init", "-q"]);
    write(root, ".gitignore", "build/\n*.log\n");
    for path in ["build/a.js", "build/sub/b.js", "top.log", "a.ts"] {
        write(root, path, "x");
    }
    let mut stats = ScanSkipStats::default();
    scan_directory_with_options(root, &ScanConfig::default(), None, Some(&mut stats));
    assert_eq!(stats.ignored_paths, 2, "git ignore folder and file");
    assert_eq!(stats.ignored_data, stats.ignored_paths);

    for path in ["gen/x.ts", "a.snap", "b.snap"] {
        write(root, path, "x");
    }
    let config = ScanConfig {
        exclude: vec!["gen/".into(), "*.snap".into()],
        ..Default::default()
    };
    let mut stats = ScanSkipStats::default();
    scan_directory_with_options(root, &config, None, Some(&mut stats));
    assert_eq!(stats.ignored_paths, 5, "git ignore plus project exclude");
    assert_eq!(stats.ignored_data, stats.ignored_paths);
}

#[test]
fn ignored_tally_git_and_walk_count_the_same_tree_and_keep_included_files() {
    let tree = TempDir::new("ignored-tally-both");
    let parked = TempDir::new("ignored-tally-parked-git");
    let root = &tree.path;
    git(root, &["init", "-q"]);
    write(root, ".gitignore", "*.tmp\nbuild/\n*.log\nthird/\n");
    for path in [
        "flat/a.tmp", "flat/b.tmp", "build/o.js", "build/sub/p.js", "top.log",
        "node_modules/x/i.js", "dist/out.ts", "third/keep/k.ts", "third/v.js", "src.ts",
    ] {
        write(root, path, "x");
    }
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
    assert_eq!(git_stats.ignored_paths, 7, "git count for mixed tree");
    assert_eq!(walk_stats.ignored_paths, 7, "walk count for mixed tree");
    assert_eq!(git_stats.ignored_data, git_stats.ignored_paths);
    assert_eq!(walk_stats.ignored_data, walk_stats.ignored_paths);
    assert!(git_files.iter().any(|p| p == "third/keep/k.ts"), "git re-admits included file");
    assert!(walk_files.iter().any(|p| p == "third/keep/k.ts"), "walk re-admits included file");
}

#[test]
fn ignored_tally_git_counts_ignored_paths_inside_an_embedded_repo_as_the_walk_does() {
    let tree = TempDir::new("ignored-tally-embedded-both");
    let parked = TempDir::new("ignored-tally-embedded-parked-git");
    let root = &tree.path;
    git(root, &["init", "-q"]);
    write(root, ".gitignore", "*.log\n");
    write(root, "root.log", "x");
    write(root, "libs/inner/.gitignore", "*.tmp\nout/\n");
    for path in ["libs/inner/a.ts", "libs/inner/x.tmp", "libs/inner/out/a.ts", "libs/inner/out/sub/b.ts"] {
        write(root, path, "x");
    }
    git(&root.join("libs/inner"), &["init", "-q"]);

    let mut git_stats = ScanSkipStats::default();
    scan_directory_with_options(root, &ScanConfig::default(), None, Some(&mut git_stats));
    fs::rename(root.join(".git"), parked.path.join(".git")).unwrap();
    let mut walk_stats = ScanSkipStats::default();
    scan_directory_with_options(root, &ScanConfig::default(), None, Some(&mut walk_stats));
    fs::rename(parked.path.join(".git"), root.join(".git")).unwrap();
    assert_eq!(walk_stats.ignored_paths, 3, "walk counts root and embedded ignored paths");
    assert_eq!(git_stats.ignored_paths, 3, "git counts root and embedded ignored paths");
    assert_eq!(git_stats.ignored_data, git_stats.ignored_paths);
    assert_eq!(walk_stats.ignored_data, walk_stats.ignored_paths);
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

#[test]
fn ignored_tally_walk_accumulates_across_scans() {
    let tree = TempDir::new("ignored-tally-accumulate");
    write(&tree.path, ".gitignore", "*.log\n");
    write(&tree.path, "top.log", "x");
    let mut stats = ScanSkipStats { ignored_paths: 5, ..Default::default() };
    for expected in [6, 7] {
        scan_directory_with_options(&tree.path, &ScanConfig::default(), None, Some(&mut stats));
        assert_eq!(stats.ignored_paths, expected, "walk accumulates to {expected}");
        assert_eq!(stats.ignored_data, stats.ignored_paths - 5);
    }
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
    assert_eq!(stats.ignored_paths, 0, "index folders and broken symlink are not counted");
    assert_eq!(stats.ignored_data, stats.ignored_paths);
}
