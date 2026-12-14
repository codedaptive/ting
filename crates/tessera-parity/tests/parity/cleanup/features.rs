//! Each feature runs every named case even when an earlier expectation fails.
use super::*;

#[test]
fn fixture_ownership() {
    crate::cases::run(3, &[
        git_tests::CASES,
        dir_drop_tests::CASES,
        guard_observation_kernel_pending::guard_regressions::CASES,
        guard_regressions::guard_observation_tests::CASES,
        guard_output::guard_output_tests::CASES,
        guard_reaper_tests::CASES,
        guard_regressions::CASES,
    ]);
}

#[test]
fn fork_processes() {
    crate::cases::run(4, &[
        fork_open_dbs_tests::CASES,
        idle_close_tests::CASES,
        shim_evidence_tests::CASES,
    ]);
}

#[test]
fn language_and_scenario_cleanup() {
    crate::cases::run(4, &[
        lang_harness_tests::CASES,
        scenario_tests::CASES,
        skipped_tests::CASES,
    ]);
}

#[cfg(target_os = "macos")]
#[test]
fn identity_and_polling() {
    crate::cases::run(4, &[
        inspection_tests::snapshot_revalidation_tests::CASES,
    ]);
}
