//! Give the script drives their own deadline, separate from the mapper and CLI skips.
use super::*;

#[test]
fn fork_mcp_answers() {
    crate::cases::run(1, &[mapping_tests::CASES]);
}

#[test]
fn fork_mcp_goldens() {
    crate::cases::run(3, &[harness_tests::CASES]);
}

#[test]
fn fork_mcp_skips() {
    crate::cases::run(3, &[skipped_tests::CASES]);
}
