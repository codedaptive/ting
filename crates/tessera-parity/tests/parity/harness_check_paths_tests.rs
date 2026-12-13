//! A misspelt --exact path silently runs zero tests. Match every drive to
//! its compiled entry, then check libtest's actual listing in the drive build.
use std::collections::BTreeSet;

fn each_harness_check_names_an_ignored_test_of_this_binary() {
    let entries = [
        crate::cleanup::inspection_tests::STEP,
        crate::run_normalise::entry::STEP,
        crate::run_compare::entry::STEP,
        crate::run_scenarios::entry::STEP,
        crate::run_lang::entry::STEP,
        crate::scorecard::run_score::entry::STEP,
        crate::done::xiu::run_done_11::entry::STEP,
        crate::done::cold_index::run_done_4::entry::STEP,
        crate::done::overlay::run_done_6::entry::STEP,
        crate::done::served::run_done_7::entry::STEP,
        crate::done::vcs::run_done_9::entry::STEP,
        crate::done::completeness::run_done_13::entry::STEP,
        crate::done::uncertainty::run_done_14::entry::STEP,
        crate::done::freshness::run_done_15::entry::STEP,
    ];
    let paths: BTreeSet<_> = entries.iter()
        .map(|(path, _)| path.split_once("::").unwrap().1)
        .collect();
    let commands: Vec<_> = include_str!("jin.toml").lines()
        .filter(|line| line.starts_with("run") && line.contains("--ignored --exact"))
        .collect();
    assert_eq!(commands.len(), 14);
    assert!(commands.iter().all(|line| line.contains("--features harness ")));
    let configured: BTreeSet<_> = commands.iter()
        .map(|line| line.trim_end_matches('"').split_whitespace().last().unwrap())
        .collect();
    assert_eq!(paths.len(), 14);
    assert_eq!(paths, configured);

    #[cfg(feature = "harness")]
    {
        let listed = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--list", "--ignored"]).output().unwrap();
        assert!(listed.status.success());
        let listed = String::from_utf8(listed.stdout).unwrap();
        for path in paths {
            assert!(listed.lines().any(|line| line == format!("{path}: test")), "{path} is not listed:\n{listed}");
        }
    }
}

case_table! { each_harness_check_names_an_ignored_test_of_this_binary, }
