//! Each feature runs every named case even when an earlier expectation fails.
use super::*;

#[test]
fn adapter_commands() {
    crate::cases::run(4, &[
        bin_validation_tests::CASES,
        exit_grace_tests::CASES,
        index_init_tests::CASES,
        passthrough_tests::CASES,
        query_mapping_tests::CASES,
        scenario_verbs_tests::CASES,
        session_env_tests::CASES,
        skipped_tests::CASES,
        unwrap_tests::CASES,
        version_tests::CASES,
    ]);
}

#[test]
fn session_measurements() {
    crate::cases::run(4, &[
        many_sessions_tests::CASES,
        prepare_upstream_tests::CASES,
        rss_sample_tests::CASES,
    ]);
}

#[test]
fn daemon_stop() {
    crate::cases::run(4, &[
        stop_tests::CASES,
    ]);
}
