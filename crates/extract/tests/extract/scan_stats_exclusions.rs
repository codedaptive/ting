// codechi:test rit
//! Files filtered out before source detection are not tallied: gitignored or excluded paths and built-in default
//! folders on both enumeration paths, plus index folders (Ting's `.ccting` and CodeGraph's `.codegraph`), which the
//! fallback walk never enters. A nested `.gitignore` applies to its folder's subtree, not sibling folders.

use ::source_files::ScanConfig;

use crate::scan_stats_support::{git_tree, plain_tree, scan, scan_both, tally};

#[test]
fn gitignored_unsupported_files_are_not_tallied() {
    let files = [
        (".gitignore", "secret.move\nbuild-tmp/\n"),
        ("secret.move", "x"),
        ("build-tmp/x.pl", "x"),
        ("keep.move", "x"),
    ];
    let (git, plain) = scan_both("excl-gitignore", &files, &ScanConfig::default());
    for run in [git, plain] {
        assert!(run.files.is_empty());
        assert_eq!(run.stats.unsupported_by_extension, tally(&[(".move", 1)]));
    }
}

#[test]
fn a_nested_gitignore_applies_only_to_its_own_folder() {
    let files = [("sub/.gitignore", "*.move\n"), ("sub/a.move", "x"), ("other/b.move", "x"), ("c.move", "x")];
    let (git, plain) = scan_both("excl-nested", &files, &ScanConfig::default());
    for run in [git, plain] {
        assert!(run.files.is_empty());
        assert_eq!(run.stats.unsupported_by_extension, tally(&[(".move", 2)]));
    }
}

#[test]
fn excluded_unsupported_files_are_not_tallied_when_untracked() {
    let files = [("legacy/old.move", "x"), ("legacy/keep.pl", "x"), ("keep.move", "x")];
    let config = ScanConfig { exclude: vec!["legacy/".to_string()], ..Default::default() };
    let (git, plain) = scan_both("excl-untracked", &files, &config);
    for run in [git, plain] {
        assert!(run.files.is_empty());
        assert_eq!(run.stats.unsupported_by_extension, tally(&[(".move", 1)]));
    }
}

#[test]
fn excluded_unsupported_files_are_not_tallied_when_tracked() {
    let files = [("legacy/old.move", "x"), ("legacy/keep.pl", "x"), ("keep.move", "x")];
    let config = ScanConfig { exclude: vec!["legacy/".to_string()], ..Default::default() };
    let git = git_tree("excl-tracked-git", &files, true);
    let plain = plain_tree("excl-tracked-plain", &files);
    for root in [&git.root, &plain.root] {
        let run = scan(root, &config);
        assert!(run.files.is_empty());
        assert_eq!(run.stats.unsupported_by_extension, tally(&[(".move", 1)]));
    }
}

#[test]
fn default_data_folders_are_never_tallied_on_either_path() {
    let files = [
        ("node_modules/pkg/index.move", "x"),
        ("dist/bundle.pl", "x"),
        ("target/t.move", "x"),
        ("coverage/lcov.pl", "x"),
        ("vendor/v.pl", "x"),
        ("keep.move", "x"),
    ];
    let (git, plain) = scan_both("excl-defaults", &files, &ScanConfig::default());
    for run in [git, plain] {
        assert!(run.files.is_empty());
        assert_eq!(run.stats.unsupported_by_extension, tally(&[(".move", 1)]));
    }
}

#[test]
fn index_folders_are_never_walked() {
    let plain = plain_tree(
        "excl-index",
        &[
            (".codegraph/w.move", "x"),
            (".codegraph-wsl/x.pl", "x"),
            (".ccting/y.move", "x"),
            (".ccting-wsl/z.pl", "x"),
            ("keep.move", "x"),
        ],
    );
    let run = scan(&plain.root, &ScanConfig::default());
    assert!(run.files.is_empty());
    assert_eq!(run.stats.unsupported_by_extension, tally(&[(".move", 1)]));
}
