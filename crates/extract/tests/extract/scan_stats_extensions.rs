// codechi:test rit
//! The unsupported-extension tally on both enumeration paths: how an extension is read (as Node's `path.extname`
//! reads a file name), what is and is not counted, and the caller's map, which is added to and never reset.

use std::collections::HashMap;

use ::source_files::scan_directory_with_options;
use ::source_files::ScanConfig;
use ::source_files::ScanSkipStats;
use ::shared::Language;

use crate::scan_stats_support::{git_tree, plain_tree, scan_both, scan_with, sorted, tally};

/// A map that already holds counts, as a caller may pass in.
fn prepared() -> ScanSkipStats {
    let mut stats = ScanSkipStats::default();
    stats.unsupported_by_extension = tally(&[(".move", 5), (".zig", 1)]);
    stats
}

#[test]
fn scan_stats_splits_passed_over_code_and_data_on_both_paths() {
    let files = [("a.move", "x"), ("b.pl", "x"), ("c.gz", "x"), ("notes.txt", "x"), ("src/main.rs", "x")];
    let (git, plain) = scan_both("ext-code-data", &files, &ScanConfig::default());
    for (path, run) in [("git", git), ("walk", plain)] {
        assert_eq!(run.stats.passed_over_code, 2, "{path}");
        assert_eq!(run.stats.passed_over_data, 2, "{path}");
    }
}

#[test]
fn extensions_are_lowercased_and_keep_their_dot() {
    let files = [("A.MOVE", "x"), ("b.move", "x"), ("c.Move", "x")];
    let (git, plain) = scan_both("ext-case", &files, &ScanConfig::default());
    for run in [git, plain] {
        assert!(run.files.is_empty());
        assert_eq!(run.stats.unsupported_by_extension, tally(&[(".move", 3)]));
    }
}

#[test]
fn only_the_final_suffix_counts_when_a_name_has_several_dots() {
    let (git, plain) = scan_both("ext-dots", &[("x.tar.gz", "x"), ("y.bak.pl", "x")], &ScanConfig::default());
    for run in [git, plain] {
        assert_eq!(run.stats.unsupported_by_extension, tally(&[(".gz", 1), (".pl", 1)]));
    }
}

#[test]
fn a_dotfile_without_a_second_dot_counts_nothing() {
    let (git, plain) = scan_both("ext-dotfile", &[(".bashrc", "x"), (".editorconfig", "x")], &ScanConfig::default());
    for run in [git, plain] {
        assert!(run.files.is_empty());
        assert!(run.stats.unsupported_by_extension.is_empty());
    }
}

#[test]
fn a_dotfile_with_a_second_dot_counts_its_last_suffix() {
    let (git, plain) = scan_both("ext-env", &[(".env.local", "x")], &ScanConfig::default());
    for run in [git, plain] {
        assert_eq!(run.stats.unsupported_by_extension, tally(&[(".local", 1)]));
    }
}

#[test]
fn a_trailing_dot_counts_under_the_key_dot() {
    let (git, plain) = scan_both("ext-trailing", &[("notes.", "x")], &ScanConfig::default());
    for run in [git, plain] {
        assert_eq!(run.stats.unsupported_by_extension, tally(&[(".", 1)]));
    }
}

#[test]
fn names_without_an_extension_count_nothing() {
    let files = [("Makefile", "x"), ("LICENSE", "x"), ("docs.v1/README", "x")];
    let (git, plain) = scan_both("ext-none", &files, &ScanConfig::default());
    for run in [git, plain] {
        assert!(run.files.is_empty());
        assert!(run.stats.unsupported_by_extension.is_empty());
    }
}

#[test]
fn a_dot_in_a_folder_name_does_not_leak_into_the_key() {
    let (git, plain) = scan_both("ext-folder-dot", &[("dir.v1/x.move", "x")], &ScanConfig::default());
    for run in [git, plain] {
        assert_eq!(run.stats.unsupported_by_extension, tally(&[(".move", 1)]));
    }
}

#[test]
fn json_and_markdown_outside_the_extension_map_are_unsupported_and_counted() {
    let files = [("package.json", "{}"), ("README.md", "# x")];
    let (git, plain) = scan_both("ext-json-md", &files, &ScanConfig::default());
    for run in [git, plain] {
        assert!(run.files.is_empty());
        assert_eq!(run.stats.unsupported_by_extension, tally(&[(".json", 1), (".md", 1)]));
    }
}

#[test]
fn supported_extensions_in_any_case_are_accepted_and_never_tallied() {
    let files = [("App.TS", "x"), ("lib.ts", "x"), ("View.TSX", "x")];
    let (git, plain) = scan_both("ext-accepted-case", &files, &ScanConfig::default());
    for run in [git, plain] {
        assert_eq!(sorted(&run.files), ["App.TS", "View.TSX", "lib.ts"]);
        assert!(run.stats.unsupported_by_extension.is_empty());
    }
}

#[test]
fn only_rejected_files_count_beside_accepted_ones() {
    let files = [("a.ts", "x"), ("b.move", "x"), ("c.move", "x")];
    let (git, plain) = scan_both("ext-mix", &files, &ScanConfig::default());
    for run in [git, plain] {
        assert_eq!(run.files, ["a.ts"]);
        assert_eq!(run.stats.unsupported_by_extension, tally(&[(".move", 2)]));
    }
}

#[test]
fn a_configured_extension_is_accepted_and_tallies_nothing() {
    let overrides = HashMap::from([(".jsm".to_string(), Language::Javascript)]);
    let config = ScanConfig { overrides, ..Default::default() };
    let (git, plain) = scan_both("ext-override-on", &[("lib/x.jsm", "x")], &config);
    for run in [git, plain] {
        assert_eq!(run.files, ["lib/x.jsm"]);
        assert!(run.stats.unsupported_by_extension.is_empty());
    }
}

#[test]
fn without_the_configured_extension_the_same_file_is_counted() {
    let (git, plain) = scan_both("ext-override-off", &[("lib/x.jsm", "x")], &ScanConfig::default());
    for run in [git, plain] {
        assert!(run.files.is_empty());
        assert_eq!(run.stats.unsupported_by_extension, tally(&[(".jsm", 1)]));
    }
}

#[test]
fn shopify_template_json_inside_a_theme_is_accepted_and_other_json_is_counted() {
    let files = [
        ("layout/theme.liquid", "<html></html>"),
        ("templates/index.json", "{}"),
        ("config/settings_data.json", "{}"),
        ("package.json", "{}"),
    ];
    let (git, plain) = scan_both("ext-shopify", &files, &ScanConfig::default());
    for run in [git, plain] {
        assert_eq!(sorted(&run.files), ["layout/theme.liquid", "templates/index.json"]);
        assert_eq!(run.stats.unsupported_by_extension, tally(&[(".json", 2)]));
    }
}

#[test]
fn template_json_outside_a_shopify_theme_is_counted() {
    let (git, plain) = scan_both("ext-no-theme", &[("templates/x.json", "{}")], &ScanConfig::default());
    for run in [git, plain] {
        assert!(run.files.is_empty());
        assert_eq!(run.stats.unsupported_by_extension, tally(&[(".json", 1)]));
    }
}

#[test]
fn play_routes_and_otp_application_files_are_accepted_and_never_tallied() {
    let files = [
        ("conf/routes", "GET / controllers.Home.index"),
        ("ebin/app.app", "{application, app, []}."),
        ("src/app.app.src", "{application, app, []}."),
    ];
    let (git, plain) = scan_both("ext-routes-otp", &files, &ScanConfig::default());
    for run in [git, plain] {
        assert_eq!(sorted(&run.files), ["conf/routes", "ebin/app.app", "src/app.app.src"]);
        assert!(run.stats.unsupported_by_extension.is_empty());
    }
}

#[test]
fn the_scan_adds_to_entries_the_caller_already_holds() {
    let git = git_tree("ext-prepared-git", &[("a.move", "x")], false);
    let plain = plain_tree("ext-prepared-plain", &[("a.move", "x")]);
    for root in [&git.root, &plain.root] {
        let run = scan_with(root, &ScanConfig::default(), prepared());
        assert_eq!(run.stats.unsupported_by_extension, tally(&[(".move", 6), (".zig", 1)]));
    }
}

#[test]
fn the_callers_map_is_added_to_on_every_scan_and_never_reset() {
    let plain = plain_tree("ext-accumulate", &[("a.move", "x"), ("a.ts", "x")]);
    let mut stats = ScanSkipStats::default();
    scan_directory_with_options(&plain.root, &ScanConfig::default(), None, Some(&mut stats));
    assert_eq!(stats.unsupported_by_extension, tally(&[(".move", 1)]));
    scan_directory_with_options(&plain.root, &ScanConfig::default(), None, Some(&mut stats));
    assert_eq!(stats.unsupported_by_extension, tally(&[(".move", 2)]));
}
