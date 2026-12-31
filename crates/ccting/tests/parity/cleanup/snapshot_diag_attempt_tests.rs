// codechi:test zit
//! The snapshot diag retry rule accepts a retry only with the complete cap evidence and no signal records.
use super::snapshot_diag_attempt::answered_attempt;
use crate::test_dir::TestDir;

const FIRST: &str = "invocation=1 kind=timeout cap_ms=10000 code=ETIMEDOUT signal=SIGKILL";
const SECOND: &str = "invocation=2 kind=exit cap_ms=10000 code=none signal=none";

fn trace(first: &str, second: &str) -> String {
    format!("{first}\n{second}\n")
}

#[test]
fn complete_timeout_evidence_without_term_records_answers_on_attempt_two() {
    let state = TestDir::new("snapshot-diag-attempt-evidence");
    for cap_ms in [2000, 10000] {
        let first = format!("invocation=1 kind=timeout cap_ms={cap_ms} code=ETIMEDOUT signal=SIGKILL");
        assert_eq!(answered_attempt(&trace(&first, SECOND), &state.path, cap_ms), 2);
    }
}

#[test]
fn successful_second_child_answers_on_attempt_two() {
    let state = TestDir::new("snapshot-diag-attempt-success");
    let second = "invocation=2 kind=success cap_ms=10000 code=none signal=none";
    assert_eq!(answered_attempt(&trace(FIRST, second), &state.path, 10000), 2);
}

#[test]
fn server_term_record_disallows_attempt_two() {
    let state = TestDir::new("snapshot-diag-attempt-server-term");
    std::fs::write(state.path.join("server.term"), "").unwrap();
    assert_eq!(answered_attempt(&trace(FIRST, SECOND), &state.path, 10000), 1);
}

#[test]
fn builder_term_record_disallows_attempt_two() {
    let state = TestDir::new("snapshot-diag-attempt-builder-term");
    std::fs::write(state.path.join("builder.term"), "").unwrap();
    assert_eq!(answered_attempt(&trace(FIRST, SECOND), &state.path, 10000), 1);
}

#[test]
fn timeout_below_supplied_cap_disallows_attempt_two() {
    let state = TestDir::new("snapshot-diag-attempt-short-cap");
    let first = "invocation=1 kind=timeout cap_ms=2000 code=ETIMEDOUT signal=SIGKILL";
    assert_eq!(answered_attempt(&trace(first, SECOND), &state.path, 10000), 1);
}

#[test]
fn first_exit_disallows_attempt_two() {
    let state = TestDir::new("snapshot-diag-attempt-exit");
    let first = "invocation=1 kind=exit cap_ms=10000 code=ETIMEDOUT signal=SIGKILL";
    assert_eq!(answered_attempt(&trace(first, SECOND), &state.path, 10000), 1);
}

#[test]
fn missing_timeout_code_disallows_attempt_two() {
    let state = TestDir::new("snapshot-diag-attempt-missing-code");
    let first = "invocation=1 kind=timeout cap_ms=10000 signal=SIGKILL";
    assert_eq!(answered_attempt(&trace(first, SECOND), &state.path, 10000), 1);
}

#[test]
fn other_timeout_code_disallows_attempt_two() {
    let state = TestDir::new("snapshot-diag-attempt-other-code");
    let first = "invocation=1 kind=timeout cap_ms=10000 code=EIO signal=SIGKILL";
    assert_eq!(answered_attempt(&trace(first, SECOND), &state.path, 10000), 1);
}

#[test]
fn sigterm_instead_of_sigkill_disallows_attempt_two() {
    let state = TestDir::new("snapshot-diag-attempt-sigterm");
    let first = "invocation=1 kind=timeout cap_ms=10000 code=ETIMEDOUT signal=SIGTERM";
    assert_eq!(answered_attempt(&trace(first, SECOND), &state.path, 10000), 1);
}

#[test]
fn second_timeout_disallows_answered_attempt_two() {
    let state = TestDir::new("snapshot-diag-attempt-second-timeout");
    let second = "invocation=2 kind=timeout cap_ms=10000 code=ETIMEDOUT signal=SIGKILL";
    assert_eq!(answered_attempt(&trace(FIRST, second), &state.path, 10000), 1);
}

#[test]
fn one_line_disallows_attempt_two() {
    let state = TestDir::new("snapshot-diag-attempt-one-line");
    assert_eq!(answered_attempt(FIRST, &state.path, 10000), 1);
}

#[test]
fn three_lines_disallow_attempt_two() {
    let state = TestDir::new("snapshot-diag-attempt-three-lines");
    assert_eq!(answered_attempt(&format!("{FIRST}\n{SECOND}\n{SECOND}\n"), &state.path, 10000), 1);
}

#[test]
fn empty_trace_disallows_attempt_two() {
    let state = TestDir::new("snapshot-diag-attempt-empty");
    assert_eq!(answered_attempt("", &state.path, 10000), 1);
}

#[test]
fn evidence_tokens_are_order_independent_and_whitespace_separated() {
    let state = TestDir::new("snapshot-diag-attempt-tokens");
    let first = "signal=SIGKILL\tcode=ETIMEDOUT  cap_ms=10000 kind=timeout invocation=1";
    assert_eq!(answered_attempt(&trace(first, SECOND), &state.path, 10000), 2);
}

#[test]
fn partial_token_matches_are_not_timeout_evidence() {
    let state = TestDir::new("snapshot-diag-attempt-partial-token");
    let first = "invocation=1 kind=timeout cap_ms=100000 code=ETIMEDOUT signal=SIGKILL";
    assert_eq!(answered_attempt(&trace(first, SECOND), &state.path, 10000), 1);
}
