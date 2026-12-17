use source_data::IndexAnswer;
use std::fs;
use std::path::{Path, PathBuf};

use shared::{test_repo::git, test_support::TempDir};
use source_files::*;
use shared_model::ScanConfig;
use IndexAnswer::{Excluded, Ignored, Indexed, Missing, NotAFile, NotSource, OutsideRoot};

fn write(root: &Path, rel: &str, body: &str) {
    let path = root.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, body).unwrap();
}

fn check(root: &Path, config: &ScanConfig, rows: &[(PathBuf, IndexAnswer)]) {
    let scanned = scan_directory_with_options(root, config, None, None);
    for path in &scanned {
        assert_eq!(would_index(root, Path::new(path), config), Indexed, "scan returned {path}; scan: {scanned:?}");
    }
    let paths: Vec<_> = rows.iter().map(|(path, _)| path.clone()).collect();
    let batch = would_index_all(root, &paths, config);
    assert_eq!(batch.len(), rows.len(), "batch must return one answer per path");
    for ((path, expected), answer) in rows.iter().zip(batch) {
        let single = would_index(root, path, config);
        assert_eq!(single, *expected, "single: {}; scan: {scanned:?}", path.display());
        assert_eq!(answer, *expected, "batch: {}; scan: {scanned:?}", path.display());
        assert_eq!(answer, single, "batch and single: {}", path.display());
    }
}

fn configured() -> ScanConfig {
    ScanConfig {
        include: vec!["included/".into()],
        exclude: vec!["excluded/".into(), "included/secret/".into()],
        ..Default::default()
    }
}

#[test]
fn walk_root_reports_each_path_and_matches_its_scan() {
    let tree = TempDir::new("would-index-walk");
    let outside = TempDir::new("would-index-outside");
    let root = &tree.path;
    for rel in [
        "src/a.rs",
        "ignored.ts",
        "nested/hidden.ts",
        "node_modules/x.ts",
        ".ccting/x.ts",
        ".codegraph/x.ts",
        ".git/x.ts",
        "README.md",
        "a.move",
        "excluded/x.ts",
        "included/ok.ts",
        "included/secret/x.ts",
    ] {
        write(root, rel, "x");
    }
    write(root, ".gitignore", "ignored.ts\nincluded/\n");
    write(root, "nested/.gitignore", "hidden.ts\n");
    write(&outside.path, "outside.rs", "x");
    check(
        root,
        &configured(),
        &[
            ("src/a.rs".into(), Indexed),
            ("ignored.ts".into(), Ignored),
            ("nested/hidden.ts".into(), Ignored),
            ("node_modules/x.ts".into(), Ignored),
            (".ccting/x.ts".into(), Ignored),
            (".codegraph/x.ts".into(), Ignored),
            (".git/x.ts".into(), Ignored),
            ("README.md".into(), NotSource),
            ("a.move".into(), NotSource),
            ("excluded/x.ts".into(), Excluded),
            ("included/ok.ts".into(), Indexed),
            ("included/secret/x.ts".into(), Excluded),
            ("src".into(), NotAFile),
            (".".into(), NotAFile),
            ("missing.rs".into(), Missing),
            ("../outside.rs".into(), OutsideRoot),
            (outside.path.join("outside.rs"), OutsideRoot),
            (root.join("src/a.rs"), Indexed),
        ],
    );
}

#[test]
fn git_root_reports_tracked_untracked_and_excluded_paths() {
    let tree = TempDir::new("would-index-git");
    let root = &tree.path;
    for rel in ["nested/tracked.ts", "excluded/tracked.ts", "node_modules/x.ts"] {
        write(root, rel, "x");
    }
    git(root, &["init", "-q"]);
    git(root, &["add", "-f", "nested/tracked.ts", "excluded/tracked.ts", "node_modules/x.ts"]);
    git(root, &["commit", "-qm", "tracked files"]);
    for rel in [
        "ignored.ts",
        "nested/untracked.ts",
        "untracked.ts",
        "included/ok.ts",
        "included/secret/x.ts",
        "README.md",
        ".git/hooks/x.ts",
    ] {
        write(root, rel, "x");
    }
    write(root, ".gitignore", "ignored.ts\nincluded/\n");
    write(root, "nested/.gitignore", "*.ts\n");
    check(
        root,
        &configured(),
        &[
            ("nested/tracked.ts".into(), Indexed),
            ("ignored.ts".into(), Ignored),
            ("nested/untracked.ts".into(), Ignored),
            ("untracked.ts".into(), Indexed),
            ("excluded/tracked.ts".into(), Excluded),
            ("included/ok.ts".into(), Indexed),
            ("included/secret/x.ts".into(), Excluded),
            ("node_modules/x.ts".into(), Ignored),
            ("README.md".into(), NotSource),
            (".git/hooks/x.ts".into(), Ignored),
        ],
    );
}

#[path = "support/git_paths.rs"]
mod git_paths;

#[test]
fn empty_batch_and_missing_root() {
    let tree = TempDir::new("empty-batch");
    let root = tree.path.join("missing");
    let config = ScanConfig::default();
    assert!(would_index_all::<&str>(&root, &[], &config).is_empty());
    assert_eq!(would_index_all(&root, &["../a", "../b"], &config), [OutsideRoot, OutsideRoot]);
    assert!(scan_directory(&root, &config).is_empty());
    let scope = build_scope_ignore(&root, &config, Some(&[]));
    assert!(scope.ignores("node_modules/a"));
    assert!(!scope.ignores("a.rs"));
}
