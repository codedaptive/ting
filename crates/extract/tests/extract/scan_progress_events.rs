// codechi:test rit
//! Per-file progress for files accepted by the git filtering loop or filesystem walk: one synchronous call per
//! acceptance, in result order, counting from one for each invocation. Files rejected or filtered out get no event.
//! The callback runs during acceptance, not in a later pass over results; git has already collected its listing.
//! These fixtures have no forced includes; `scan_progress_include` covers the fallback's silent final union.

use std::panic::{self, AssertUnwindSafe};
use std::path::Path;

use ::source_files::scan_directory;
use ::source_files::scan_directory_with_options;
use ::source_files::ScanConfig;
use ::source_files::ScanSkipStats;

use crate::scan_stats_support::{
    assert_progress_matches, git_tree, plain_tree, scan_both, scan_with, sorted, tally, tree, Tree,
};

#[test]
fn progress_reports_each_accepted_file_in_result_order_on_both_paths() {
    let files = [
        ("src/app.ts", "x"),
        ("lib/util.py", "x"),
        ("deep/er/nested/mod.rs", "x"),
        ("a.move", "x"),
        ("docs/guide.md", "x"),
    ];
    let (git, plain) = scan_both("progress-order", &files, &ScanConfig::default());
    for run in [git, plain] {
        assert_eq!(sorted(&run.files), ["deep/er/nested/mod.rs", "lib/util.py", "src/app.ts"]);
        assert_progress_matches(&run);
        assert!(run.events.iter().any(|(_, path)| path == "deep/er/nested/mod.rs"));
    }
}

#[test]
fn progress_is_sent_while_the_listing_is_read_not_after_it() {
    // Git lists staged entries in index order, which sorts paths, so `a.ts` is accepted before `z.move` is reached.
    // The callback stops the scan at its first call; a scan that tallied first would have counted `z.move`.
    let t = git_tree("progress-during", &[("a.ts", "x"), ("z.move", "x")], true);
    let mut stats = ScanSkipStats::default();
    let outcome = panic::catch_unwind(AssertUnwindSafe(|| {
        let mut stop = |_: usize, _: &str| panic!("stop after the first accepted file");
        scan_directory_with_options(&t.root, &ScanConfig::default(), Some(&mut stop), Some(&mut stats))
    }));
    assert!(outcome.is_err());
    assert!(stats.unsupported_by_extension.is_empty());
}

#[test]
fn progress_is_not_sent_for_unsupported_ignored_excluded_or_default_folder_files() {
    let files = [
        ("a.ts", "x"),
        ("c.tsx", "x"),
        ("b.move", "x"),
        ("ignored.ts", "x"),
        (".gitignore", "ignored.ts\n"),
        ("legacy/d.ts", "x"),
        ("node_modules/e.ts", "x"),
    ];
    let config = ScanConfig { exclude: vec!["legacy/".to_string()], ..Default::default() };
    let (git, plain) = scan_both("progress-skips", &files, &config);
    for run in [git, plain] {
        assert_eq!(sorted(&run.files), ["a.ts", "c.tsx"]);
        assert_progress_matches(&run);
    }
}

#[test]
fn each_invocation_counts_from_one_even_with_the_same_recorder() {
    let git = git_tree("per-invocation-git", &[("a.ts", "x"), ("b.ts", "x")], false);
    let plain = plain_tree("per-invocation-plain", &[("a.ts", "x"), ("b.ts", "x")]);
    for root in [&git.root, &plain.root] {
        let events = two_scans_with_one_recorder(root);
        let counts: Vec<usize> = events.iter().map(|(count, _)| *count).collect();
        assert_eq!(counts, [1, 2, 1, 2]);
        let (first, second) = events.split_at(2);
        assert_eq!(paths_of(first), paths_of(second));
    }
}

/// Two scans of `root` through one closure; returns every event, in the order reported.
fn two_scans_with_one_recorder(root: &Path) -> Vec<(usize, String)> {
    let mut events = Vec::new();
    {
        let mut record = |count: usize, path: &str| events.push((count, path.to_string()));
        scan_directory_with_options(root, &ScanConfig::default(), Some(&mut record), None);
        scan_directory_with_options(root, &ScanConfig::default(), Some(&mut record), None);
    }
    events
}

fn paths_of(events: &[(usize, String)]) -> Vec<String> {
    sorted(&events.iter().map(|(_, path)| path.clone()).collect::<Vec<_>>())
}

#[test]
fn each_optional_argument_leaves_the_returned_paths_as_they_are() {
    let files = [("a.ts", "x"), ("b.move", "x")];
    let config = ScanConfig::default();
    for t in [git_tree("independent-git", &files, false), plain_tree("independent-plain", &files)] {
        check_optional_arguments(&t, &config);
    }
}

fn check_optional_arguments(t: &Tree, config: &ScanConfig) {
    let expected = sorted(&scan_directory(&t.root, config));
    assert_eq!(expected, ["a.ts"]);
    assert_eq!(sorted(&scan_directory_with_options(&t.root, config, None, None)), expected);
    let mut record = |_: usize, _: &str| {};
    assert_eq!(sorted(&scan_directory_with_options(&t.root, config, Some(&mut record), None)), expected);
    let mut stats = ScanSkipStats::default();
    assert_eq!(sorted(&scan_directory_with_options(&t.root, config, None, Some(&mut stats))), expected);
    assert_eq!(stats.unsupported_by_extension, tally(&[(".move", 1)]));
}

#[test]
fn an_empty_root_reports_nothing_on_either_path() {
    let git = git_tree("empty-git", &[], true);
    let plain = plain_tree("empty-plain", &[]);
    for t in [&git, &plain] {
        let run = scan_with(&t.root, &ScanConfig::default(), ScanSkipStats::default());
        assert!(run.files.is_empty());
        assert!(run.events.is_empty());
        assert!(run.stats.unsupported_by_extension.is_empty());
    }
}

#[test]
fn a_missing_root_reports_nothing_and_leaves_the_caller_map_as_it_was() {
    let parent = tree("missing-parent");
    let mut stats = ScanSkipStats::default();
    stats.unsupported_by_extension = tally(&[(".move", 3)]);
    let run = scan_with(&parent.root.join("absent"), &ScanConfig::default(), stats);
    assert!(run.files.is_empty());
    assert!(run.events.is_empty());
    assert_eq!(run.stats.unsupported_by_extension, tally(&[(".move", 3)]));
}
