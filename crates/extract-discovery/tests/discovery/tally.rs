use shared_model::ScanConfig;
use crate::scan_stats_support::{
    assert_progress_matches, git_tree, plain_tree, scan, scan_both, scan_with, sorted, tally, write_bytes,
};

#[test]
fn only_the_final_suffix_counts_and_names_without_one_are_skipped() {
    let files = [("a.MOVE", ""), ("b.move", ""), ("a.tar.gz", ""), ("Makefile", ""),
                 (".env", ""), (".env.prod", ""), ("folder.rs/no_suffix", ""), ("end.", "")];
    let (git, plain) = scan_both("suffix", &files, &ScanConfig::default());
    for run in [git, plain] {
        assert!(run.files.is_empty());
        assert_eq!(run.stats.unsupported_by_extension, tally(&[(".move", 2), (".gz", 1), (".prod", 1), (".", 1)]));
    }
}

#[test]
fn scan_stats_splits_passed_over_code_and_data_on_both_paths() {
    let files = [("a.move", "x"), ("b.pl", "x"), ("c.gz", "x"), ("notes.txt", "x"), ("README.md", "x"), ("src/main.rs", "x")];
    let (git, plain) = scan_both("ext-code-data", &files, &ScanConfig::default());
    for (path, run) in [("git", git), ("walk", plain)] {
        assert_eq!(run.files, ["src/main.rs"]);
        assert_eq!(run.stats.unsupported_by_extension, tally(&[(".move", 1), (".pl", 1), (".gz", 1), (".txt", 1), (".md", 1)]));
        assert_eq!(run.stats.passed_over_code, 2, "{path}");
        assert_eq!(run.stats.passed_over_data, 3, "{path}");
    }
}
#[test]
fn only_shopify_templates_inside_a_theme_are_accepted_as_json() {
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
fn supported_extensions_in_any_case_are_accepted_and_never_tallied() {
    let files = [("App.TS", "x"), ("lib.ts", "x"), ("View.TSX", "x")];
    let (git, plain) = scan_both("ext-accepted-case", &files, &ScanConfig::default());
    for run in [git, plain] {
        assert_eq!(sorted(&run.files), ["App.TS", "View.TSX", "lib.ts"]);
        assert!(run.stats.unsupported_by_extension.is_empty());
        assert_progress_matches(&run);
    }
}

#[test]
fn a_configured_extension_is_accepted_and_tallies_nothing() {
    let files = [("lib/x.jsm", "x")];
    let (git, plain) = scan_both("ext-override-off", &files, &ScanConfig::default());
    for run in [git, plain] {
        assert!(run.files.is_empty());
        assert_eq!(run.stats.unsupported_by_extension, tally(&[(".jsm", 1)]));
    }

    let overrides = [(".jsm".into(), shared_model::Language::Javascript)].into();
    let config = ScanConfig { overrides, ..Default::default() };
    let (git, plain) = scan_both("ext-override-on", &files, &config);
    for run in [git, plain] {
        assert_eq!(run.files, ["lib/x.jsm"]);
        assert!(run.stats.unsupported_by_extension.is_empty());
    }
}

#[test]
fn the_callers_map_is_added_to_on_every_scan_and_never_reset() {
    let files = [("a.move", "x"), ("b.move", "x"), ("c.pl", "x")];
    let git = git_tree("ext-prepared-git", &files, true);
    let plain = plain_tree("ext-prepared-plain", &files);
    for root in [&git.root, &plain.root] {
        let mut stats = source_data::ScanSkipStats {
            unsupported_by_extension: tally(&[(".move", 5), (".zig", 1)]),
            ..Default::default()
        };
        for count in 1..=2 {
            let run = scan_with(root, &ScanConfig::default(), stats);
            assert!(run.files.is_empty() && run.events.is_empty());
            stats = run.stats;
            assert_eq!(stats.unsupported_by_extension, tally(&[(".move", 5 + 2 * count), (".pl", count), (".zig", 1)]));
        }
    }
}

#[test]
fn an_mpeg_clip_named_ts_is_accepted_at_discovery_and_never_tallied() {
    let mut clip = vec![0u8; 188 * 40];
    for packet in clip.chunks_exact_mut(188) {
        packet[0] = 0x47;
    }
    let files = [("app.ts", "export function greet() {}"), ("gamma.ts", "x"), ("gamma-nul.ts", "x\0")];
    let git = git_tree("mpeg-git", &files, false);
    let plain = plain_tree("mpeg-walk", &files);
    for root in [&git.root, &plain.root] {
        write_bytes(root, "testdata/clip.ts", &clip);
    }
    crate::discovery_support::git(&git.root, &["add", "-A"]);
    for root in [&git.root, &plain.root] {
        let run = scan(root, &ScanConfig::default());
        assert_eq!(sorted(&run.files), ["app.ts", "gamma-nul.ts", "gamma.ts", "testdata/clip.ts"]);
        assert!(run.stats.unsupported_by_extension.is_empty());
    }
}
