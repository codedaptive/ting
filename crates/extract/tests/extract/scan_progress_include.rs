// codechi:test rit
//! The `include` union and progress match the fork's loop boundaries. Git-side includes enter the acceptance loop
//! and are reported there. The fallback's final union emits no events and changes no accepted count or skip tally;
//! a file accepted during the walk still has its walk event. The returned list holds each path once.

use ::source_files::ScanConfig;

use crate::scan_stats_support::{assert_progress_matches, scan_both, sorted};

fn with_include(pattern: &str) -> ScanConfig {
    ScanConfig { include: vec![pattern.to_string()], ..Default::default() }
}

#[test]
fn a_forced_in_file_is_reported_on_git_and_only_appended_on_the_walk() {
    let files = [("a.ts", "x"), ("hidden.ts", "x"), (".gitignore", "hidden.ts\n")];
    let (git, plain) = scan_both("include-quirk", &files, &with_include("hidden.ts"));

    assert_eq!(sorted(&git.files), ["a.ts", "hidden.ts"]);
    assert_progress_matches(&git);

    assert_eq!(plain.files, ["a.ts", "hidden.ts"]);
    assert_eq!(plain.events, [(1, "a.ts".to_string())]);
    assert!(plain.stats.unsupported_by_extension.is_empty());
}

#[test]
fn a_forced_in_file_the_walk_also_reaches_is_listed_and_reported_once() {
    let files = [("a.ts", "x"), ("keep.ts", "x")];
    let (git, plain) = scan_both("include-dedup", &files, &with_include("keep.ts"));
    for run in [git, plain] {
        assert_eq!(sorted(&run.files), ["a.ts", "keep.ts"]);
        assert_progress_matches(&run);
    }
}
