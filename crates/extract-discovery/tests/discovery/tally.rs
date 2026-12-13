use source_files::ScanConfig;
use crate::scan_stats_support::{scan_both, tally, sorted};

#[test]
fn only_the_final_suffix_counts_and_names_without_one_are_skipped() {
    let files = [("a.MOVE", ""), ("b.move", ""), ("a.tar.gz", ""), ("Makefile", ""),
                 (".env", ""), (".env.prod", ""), ("folder.rs/no_suffix", ""), ("end.", "")];
    let (git, plain) = scan_both("suffix", &files, &ScanConfig::default());
    for run in [git, plain] {
        assert_eq!(run.stats.unsupported_by_extension, tally(&[(".move", 2), (".gz", 1), (".prod", 1), (".", 1)]));
    }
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
