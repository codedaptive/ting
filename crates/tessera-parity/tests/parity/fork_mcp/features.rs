//! Each feature runs every named case even when an earlier expectation fails.
use super::*;

#[test]
fn fork_mcp_answers() {
    crate::cases::run(3, &[
        harness_tests::CASES,
        mapping_tests::CASES,
        skipped_tests::CASES,
    ]);
}
