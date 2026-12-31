// codechi:test rit
//! Revalidation through the real exported process_snapshot entry with mocked OS calls, budget and clock, not physical
//! process-exit proof. A nonempty row rejected by ROW gets the shared single retry; live identity needs two fresh,
//! coherent observations. Gone requires a zombie or liveness proof, including the extra native-shaped ESRCH probe allowed only
//! for an explicitly owned post-signal target's branded final row failure. Empty, whitespace-only, nonzero and
//! liveness-error paths get no new fallback. Darwin-shaped rows restrict this module to macOS.
//! Call notation: B is a budget check, B2000 the ps cap check, X a mocked ps invocation, K a mocked liveness probe.
#[path = "snapshot_reval_run.rs"]
mod snapshot_reval_run;

use snapshot_reval_run::{run_case, RevalRun, SECRET};

/// The room an annotation has on one 2048-byte stop line, as snapshot_diagnostics_tests counts it.
const ANNOTATION_MAX: usize = 1960;

fn assert_result(run: &RevalRun, want: &str) {
    assert_eq!(
        run.get("result"),
        Some(want),
        "the lookup did not end as {want}"
    );
}

fn assert_thrown(run: &RevalRun, want: &str, cause: &str) {
    assert_eq!(
        run.get("thrown"),
        Some(want),
        "the wrong Error escaped process_snapshot"
    );
    assert_eq!(
        run.get("thrown_cause"),
        Some(cause),
        "the escaping Error lost or changed its cause"
    );
}

/// The ordered calls, the ps invocation count and the liveness probe count. No signal other than the probe is sent.
fn assert_calls(run: &RevalRun, sequence: &str, exec: usize, alive: usize) {
    assert_eq!(
        run.get("sequence"),
        Some(sequence),
        "the scripted call sequence changed"
    );
    assert_eq!(
        run.get("exec_calls"),
        Some(exec.to_string().as_str()),
        "the ps invocation count changed"
    );
    assert_eq!(
        run.get("alive_calls"),
        Some(alive.to_string().as_str()),
        "the liveness probe count changed"
    );
    assert_eq!(
        run.get("nonzero_signals"),
        Some("0"),
        "a signal other than the liveness probe was sent"
    );
}

/// Each returned identity field came from the fresh pair. The runner compares each one with its own expected value.
fn assert_fresh_identity(run: &RevalRun) {
    for key in [
        "stamp_from_fresh",
        "uid_from_fresh",
        "args_from_fresh",
        "env_from_fresh",
    ] {
        assert_eq!(
            run.get(key),
            Some("true"),
            "the returned identity field {key} did not come from the fresh pair"
        );
    }
}

fn assert_annotation(run: &RevalRun, key: &str, want: &str) {
    let prefix = format!("{key}=");
    let found = run
        .annotation()
        .split_whitespace()
        .find_map(|word| word.strip_prefix(prefix.as_str()));
    assert_eq!(
        found,
        Some(want),
        "the annotation does not name {key}={want}"
    );
}

/// One invocation group, `current` or `last`: invocation, cap_ms, child_elapsed_ms, outcome, status, signal and code.
fn assert_group(run: &RevalRun, prefix: &str, want: [&str; 7]) {
    let keys = [
        "invocation",
        "cap_ms",
        "child_elapsed_ms",
        "outcome",
        "status",
        "signal",
        "code",
    ];
    for (key, value) in keys.iter().zip(want) {
        assert_annotation(run, &format!("{prefix}_{key}"), value);
    }
}

/// The printed text carries no synthetic secret, and the annotation fits the room one stop line leaves for it.
fn assert_safe(run: &RevalRun) {
    assert!(
        !run.text().contains(SECRET),
        "the runner printed the synthetic secret"
    );
    assert!(
        run.annotation().len() <= ANNOTATION_MAX,
        "the annotation is {} bytes, more than the {ANNOTATION_MAX} one stop line leaves room for",
        run.annotation().len()
    );
}

/// The unmatched row carried a decoy identity. The lookup discards it, takes two fresh coherent observations on the one
/// retry, and returns only their identity. Calls: att1 [K, ps unmatched]; att2 [K, ps, ps].
#[test]
fn unmatched_lowercase_state_row_is_discarded_and_two_fresh_rows_give_the_identity() {
    let run = run_case("lower-then-fresh");
    assert_result(&run, "live");
    assert_fresh_identity(&run);
    assert_safe(&run);
    assert_calls(
        &run,
        "B,K,B2000,X:success:2000,B,B,B,K,B2000,X:success:2000,B,B2000,X:success:2000,B,B",
        3,
        2,
    );
}

/// The same discard and fresh pair for a second unmatched shape: a non-numeric uid where the first had a lowercase state.
#[test]
fn unmatched_non_numeric_uid_row_is_discarded_and_two_fresh_rows_give_the_identity() {
    let run = run_case("uid-then-fresh");
    assert_result(&run, "live");
    assert_fresh_identity(&run);
    assert_safe(&run);
    assert_calls(
        &run,
        "B,K,B2000,X:success:2000,B,B,B,K,B2000,X:success:2000,B,B2000,X:success:2000,B,B",
        3,
        2,
    );
}

/// A valid zombie row on the retry is gone by the original Z check at its first observation: two ps children in all.
#[test]
fn unmatched_row_then_valid_zombie_is_gone_on_the_second_attempt() {
    let run = run_case("lower-then-zombie");
    assert_result(&run, "gone");
    assert_safe(&run);
    assert_calls(
        &run,
        "B,K,B2000,X:success:2000,B,B,B,K,B2000,X:success:2000,B",
        2,
        2,
    );
}

/// The retry's ordinary liveness probe reports the process absent (ESRCH): gone on one ps child, with no extra probe.
#[test]
fn unmatched_row_then_absent_process_is_gone_by_the_ordinary_liveness_check() {
    let run = run_case("lower-then-absent");
    assert_result(&run, "gone");
    assert_safe(&run);
    assert_calls(&run, "B,K,B2000,X:success:2000,B,B,B,K!ESRCH", 1, 2);
}

/// Two unmatched rows are the permitted retry and no more: the second attempt fails with the row's own shape, and no
/// signal is sent. Calls: att1 [K, ps]; att2 [K, ps]; then the failure.
#[test]
fn persistent_unmatched_rows_fail_after_exactly_two_attempts_without_signals() {
    let run = run_case("persistent-lower");
    assert_result(&run, "threw");
    assert_safe(&run);
    assert_calls(
        &run,
        "B,K,B2000,X:success:2000,B,B,B,K,B2000,X:success:2000,B,B,B",
        2,
        2,
    );
    assert_annotation(&run, "kind", "unreadable-row");
    assert_annotation(&run, "attempt", "2/2");
    assert_annotation(&run, "observation", "first");
    assert_annotation(&run, "row", "unmatched");
    assert_group(
        &run,
        "current",
        ["2", "2000", "7", "success", "0", "none", "none"],
    );
    assert_group(
        &run,
        "last",
        ["2", "2000", "7", "success", "0", "none", "none"],
    );
}

/// A timed-out first attempt uses the one retry; the retry's unmatched row is a second failure and is not retried again.
#[test]
fn timeout_then_unmatched_row_shares_the_one_retry_and_fails_on_the_second_attempt() {
    let run = run_case("timeout-then-lower");
    assert_result(&run, "threw");
    assert_safe(&run);
    assert_calls(
        &run,
        "B,K,B2000,X:timeout:2000,B,B,K,B2000,X:success:2000,B,B,B",
        2,
        2,
    );
    assert_annotation(&run, "kind", "unreadable-row");
    assert_annotation(&run, "attempt", "2/2");
}

/// An unmatched first row uses the one retry; the retry's timeout is the second failure and escapes unchanged, with its
/// own cause. Calls: att1 [K, ps unmatched]; att2 [K, ps timeout].
#[test]
fn unmatched_row_then_timeout_shares_the_one_retry_and_escapes_the_second_timeout() {
    let run = run_case("lower-then-timeout");
    assert_result(&run, "threw");
    assert_thrown(&run, "X2", "C2");
    assert_safe(&run);
    assert_calls(
        &run,
        "B,K,B2000,X:success:2000,B,B,B,K,B2000,X:timeout:2000,B,B",
        2,
        2,
    );
    assert_annotation(&run, "kind", "timeout");
    assert_annotation(&run, "signal", "SIGKILL");
    assert_annotation(&run, "code", "ETIMEDOUT");
    assert_annotation(&run, "attempt", "2/2");
    assert_annotation(&run, "observation", "first");
    assert_group(
        &run,
        "current",
        [
            "2",
            "2000",
            "2000",
            "timeout",
            "none",
            "SIGKILL",
            "ETIMEDOUT",
        ],
    );
}

/// A valid first observation, an unmatched second one, then a retry whose stamp differs: the retry is rejected as an
/// inconsistent identity and nothing from the unmatched row is trusted. Calls: att1 [K, ps, ps unmatched]; att2 [K, ps].
#[test]
fn valid_first_observation_then_unmatched_then_changed_stamp_is_rejected() {
    let run = run_case("good-then-lower-then-stamp");
    assert_result(&run, "threw");
    assert_safe(&run);
    assert_calls(
        &run,
        "B,K,B2000,X:success:2000,B,B2000,X:success:2000,B,B,B,K,B2000,X:success:2000,B,B,B",
        3,
        2,
    );
    assert_annotation(&run, "kind", "generic");
    assert_annotation(&run, "attempt", "2/2");
    assert_annotation(&run, "observation", "first");
}

/// As above, with the command changed on the retry rather than the stamp: the retry is rejected as inconsistent.
#[test]
fn valid_first_observation_then_unmatched_then_changed_command_is_rejected() {
    let run = run_case("good-then-lower-then-command");
    assert_result(&run, "threw");
    assert_safe(&run);
    assert_calls(
        &run,
        "B,K,B2000,X:success:2000,B,B2000,X:success:2000,B,B,B,K,B2000,X:success:2000,B,B,B",
        3,
        2,
    );
    assert_annotation(&run, "kind", "generic");
    assert_annotation(&run, "attempt", "2/2");
}

/// As above, with only the environment changed on the retry: the retry is rejected as inconsistent.
#[test]
fn valid_first_observation_then_unmatched_then_changed_environment_is_rejected() {
    let run = run_case("good-then-lower-then-env");
    assert_result(&run, "threw");
    assert_safe(&run);
    assert_calls(
        &run,
        "B,K,B2000,X:success:2000,B,B2000,X:success:2000,B,B,B,K,B2000,X:success:2000,B,B,B",
        3,
        2,
    );
    assert_annotation(&run, "kind", "generic");
    assert_annotation(&run, "attempt", "2/2");
}

/// A valid first observation does not stand in for proof: after an unmatched second observation the retry takes two
/// fresh coherent observations, and the returned identity comes from that pair. Four ps children in all.
#[test]
fn valid_first_observation_then_unmatched_then_two_fresh_rows_is_live_on_four_calls() {
    let run = run_case("good-then-lower-then-fresh");
    assert_result(&run, "live");
    assert_fresh_identity(&run);
    assert_safe(&run);
    assert_calls(
        &run,
        "B,K,B2000,X:success:2000,B,B2000,X:success:2000,B,B,B,K,B2000,X:success:2000,B,B2000,X:success:2000,B,B",
        4,
        2,
    );
}

/// Empty ps output is not an unmatched row: no retry, one ps child, and the unchanged unreadable-row failure.
#[test]
fn empty_ps_output_is_not_retried() {
    let run = run_case("empty");
    assert_result(&run, "threw");
    assert_safe(&run);
    assert_calls(&run, "B,K,B2000,X:success:2000,B,B,B", 1, 1);
    assert_annotation(&run, "kind", "unreadable-row");
    assert_annotation(&run, "output", "empty");
    assert_annotation(&run, "attempt", "1/2");
}

/// Whitespace-only ps output trims to empty: it is not eligible either, and the lookup makes one ps child.
#[test]
fn whitespace_only_ps_output_is_not_retried() {
    let run = run_case("blank");
    assert_result(&run, "threw");
    assert_safe(&run);
    assert_calls(&run, "B,K,B2000,X:success:2000,B,B,B", 1, 1);
    assert_annotation(&run, "kind", "unreadable-row");
    assert_annotation(&run, "attempt", "1/2");
}

/// A ps child that exits nonzero is not retried, and its liveness check runs as before: the existing control.
#[test]
fn nonzero_ps_exit_is_not_retried_and_still_probes_liveness_once_more() {
    let run = run_case("exit-once");
    assert_result(&run, "threw");
    assert_thrown(&run, "X1", "C1");
    assert_safe(&run);
    assert_calls(&run, "B,K,B2000,X:exit1:2000,B,K,B", 1, 2);
    assert_annotation(&run, "kind", "exit");
    assert_annotation(&run, "status", "1");
    assert_annotation(&run, "attempt", "1/2");
}

/// The catch's budget check runs before the retry decision. Exhausted there, it wins over the unmatched row, and the
/// retry never starts. Calls: att1 [K, ps unmatched, budget exhausted at the catch].
#[test]
fn budget_exhaustion_at_the_retry_decision_beats_the_unmatched_row() {
    let run = run_case("lower-budget-at-catch");
    assert_result(&run, "threw");
    assert_thrown(&run, "E", "none");
    assert_safe(&run);
    assert_calls(&run, "B,K,B2000,X:success:2000,B,B!E,B!E", 1, 1);
    assert_annotation(&run, "kind", "deadline");
    assert_annotation(&run, "attempt", "1/2");
    assert_annotation(&run, "observation", "first");
}

/// Exhausted at the retry's liveness check, the budget error escapes instead of the unmatched row's error.
#[test]
fn budget_exhaustion_before_the_retry_beats_the_unmatched_row() {
    let run = run_case("lower-budget-before-retry");
    assert_result(&run, "threw");
    assert_thrown(&run, "E", "none");
    assert_safe(&run);
    assert_calls(&run, "B,K,B2000,X:success:2000,B,B,B!E,B!E", 1, 1);
    assert_annotation(&run, "kind", "deadline");
    assert_annotation(&run, "attempt", "2/2");
    assert_annotation(&run, "observation", "liveness");
}

/// An unknown liveness error (EPERM) on the retry is not absence: it escapes as the probe's own error, not as gone.
#[test]
fn unknown_liveness_after_an_unmatched_row_is_not_absence() {
    let run = run_case("lower-then-eperm");
    assert_result(&run, "threw");
    assert_thrown(&run, "P", "none");
    assert_safe(&run);
    assert_calls(&run, "B,K,B2000,X:success:2000,B,B,B,K!EPERM,B", 1, 2);
    assert_annotation(&run, "kind", "generic");
    assert_annotation(&run, "code", "EPERM");
    assert_annotation(&run, "observation", "liveness");
    assert_annotation(&run, "attempt", "2/2");
}

/// An unknown liveness error on the first probe is not absence either: the probe's error escapes with no ps child run.
#[test]
fn unknown_liveness_on_the_first_probe_is_not_absence() {
    let run = run_case("eperm-first");
    assert_result(&run, "threw");
    assert_thrown(&run, "P", "none");
    assert_safe(&run);
    assert_calls(&run, "B,K!EPERM,B", 0, 1);
    assert_annotation(&run, "code", "EPERM");
    assert_annotation(&run, "attempt", "1/2");
}

/// The control for every case above: two valid fresh rows and no unmatched row return the identity on the one attempt.
#[test]
fn valid_rows_control_returns_the_identity_from_two_fresh_observations() {
    let run = run_case("valid-control");
    assert_result(&run, "live");
    assert_fresh_identity(&run);
    assert_safe(&run);
    assert_calls(
        &run,
        "B,K,B2000,X:success:2000,B,B2000,X:success:2000,B,B",
        2,
        1,
    );
}

/// The persistent-unmatched sequence: two liveness probes and two ps children, each row failing, ending in the branded
/// final Error. The post-signal cases below extend it with their own probe and budget calls.
const PERSISTENT: &str = "B,K,B2000,X:success:2000,B,B,B,K,B2000,X:success:2000,B,B,B";

/// PERSISTENT without its final default-error annotation B: the proof path runs inside the attempts, before the outer
/// annotation, so proof expectations start here and add their own pre-probe, probe and post-probe calls.
const PROOF_PREFIX: &str = "B,K,B2000,X:success:2000,B,B,B,K,B2000,X:success:2000,B,B";

/// The original branded row Error escaped unchanged: unlabelled, with no cause, and with the row's own message shape.
fn assert_original_row_error(run: &RevalRun) {
    assert_eq!(
        run.get("thrown"),
        Some("other"),
        "a different Error escaped instead of the original row Error"
    );
    assert_eq!(
        run.get("thrown_shape"),
        Some("unreadable-row"),
        "the escaping Error is not the unreadable-row Error"
    );
    assert_eq!(
        run.get("thrown_cause"),
        Some("none"),
        "the original row Error gained a cause"
    );
}

/// Explicit post-signal context on the branded final row: a mocked probe throwing a captured native ESRCH returns gone.
/// Calls: att1 [K, ps row]; att2 [K, ps row]; the proof probe [budget, K!ESRCH, budget]. Returns gone with no signal.
#[test]
fn post_signal_esrch_on_the_branded_final_row_is_gone_with_one_probe() {
    let run = run_case("post-absent-esrch");
    assert_result(&run, "gone");
    assert_safe(&run);
    assert_calls(&run, &format!("{PROOF_PREFIX},B,K!ESRCH,B"), 2, 3);
}

/// A live probe after the branded final row is not absence: the original row Error escapes, with no new signal.
#[test]
fn post_signal_live_probe_keeps_the_original_row_error() {
    let run = run_case("post-probe-alive");
    assert_result(&run, "threw");
    assert_original_row_error(&run);
    assert_safe(&run);
    assert_calls(&run, &format!("{PROOF_PREFIX},B,K,B,B"), 2, 3);
    assert_annotation(&run, "kind", "unreadable-row");
    assert_annotation(&run, "attempt", "2/2");
}

/// EPERM from the proof probe is unknown, not absence: fail closed on the original row Error.
#[test]
fn post_signal_eperm_probe_fails_closed_on_the_original_row_error() {
    let run = run_case("post-probe-eperm");
    assert_result(&run, "threw");
    assert_original_row_error(&run);
    assert_safe(&run);
    assert_calls(&run, &format!("{PROOF_PREFIX},B,K!EPERM,B,B"), 2, 3);
}

/// EACCES from the proof probe is unknown, not absence: fail closed on the original row Error.
#[test]
fn post_signal_eacces_probe_fails_closed_on_the_original_row_error() {
    let run = run_case("post-probe-eacces");
    assert_result(&run, "threw");
    assert_original_row_error(&run);
    assert_safe(&run);
    assert_calls(&run, &format!("{PROOF_PREFIX},B,K!EACCES,B,B"), 2, 3);
}

/// An errno other than ESRCH from the proof probe fails closed on the original row Error.
#[test]
fn post_signal_unknown_probe_error_fails_closed_on_the_original_row_error() {
    let run = run_case("post-probe-unknown");
    assert_result(&run, "threw");
    assert_original_row_error(&run);
    assert_safe(&run);
    assert_calls(&run, &format!("{PROOF_PREFIX},B,K!UNKNOWN,B,B"), 2, 3);
}

/// An Error whose message reads ESRCH but carries no errno code is not native absence: fail closed.
#[test]
fn post_signal_message_only_esrch_fails_closed_on_the_original_row_error() {
    let run = run_case("post-probe-message-only");
    assert_result(&run, "threw");
    assert_original_row_error(&run);
    assert_safe(&run);
    assert_calls(&run, &format!("{PROOF_PREFIX},B,K!MESSAGE,B,B"), 2, 3);
}

/// An Error carrying code ESRCH but no native syscall or errno is forged, not native absence: fail closed.
#[test]
fn post_signal_forged_esrch_probe_fails_closed_on_the_original_row_error() {
    let run = run_case("post-probe-forged-esrch");
    assert_result(&run, "threw");
    assert_original_row_error(&run);
    assert_safe(&run);
    assert_calls(&run, &format!("{PROOF_PREFIX},B,K!FORGED,B,B"), 2, 3);
}

/// One wrong-field ESRCH case: it fails closed on the original row Error, makes the proof probe once as `event`, and
/// names its outcome `probe`.
fn assert_wrong_field_esrch_fails_closed(case: &str, event: &str, probe: &str) {
    let run = run_case(case);
    assert_result(&run, "threw");
    assert_original_row_error(&run);
    assert_safe(&run);
    assert_calls(&run, &format!("{PROOF_PREFIX},B,{event},B,B"), 2, 3);
    assert_probe(&run, probe);
}

/// Guard test, green on the current predicate: an Error with code ESRCH and the native errno but syscall 'open' is not
/// native absence, so the lookup fails closed and reports esrch-non-native.
#[test]
fn post_signal_esrch_with_a_wrong_syscall_fails_closed_on_the_original_row_error() {
    assert_wrong_field_esrch_fails_closed(
        "post-probe-forged-esrch-wrong-syscall",
        "K!WRONG-SYSCALL",
        "esrch-non-native",
    );
}

/// Guard test, green on the current predicate: an Error with code ESRCH and syscall 'kill' but errno -1 (EPERM's) is
/// not native absence, so the lookup fails closed and reports esrch-non-native.
#[test]
fn post_signal_esrch_with_a_wrong_errno_fails_closed_on_the_original_row_error() {
    assert_wrong_field_esrch_fails_closed(
        "post-probe-forged-esrch-wrong-errno",
        "K!WRONG-ERRNO",
        "esrch-non-native",
    );
}

/// Guard test, green on the current predicate: a plain object carrying all three native ESRCH fields is not an Error
/// instance, so the lookup fails closed; its code still classifies the outcome as esrch-non-native.
#[test]
fn post_signal_esrch_shaped_non_error_fails_closed_on_the_original_row_error() {
    assert_wrong_field_esrch_fails_closed(
        "post-probe-forged-esrch-not-error",
        "K!NOT-ERROR",
        "esrch-non-native",
    );
}

/// The deadline is exhausted before the proof probe: the probe is not made, and the budget error wins over the row.
#[test]
fn post_signal_deadline_before_the_probe_beats_the_row_and_never_reports_gone() {
    let run = run_case("post-deadline-before-probe");
    assert_result(&run, "threw");
    assert_thrown(&run, "E", "none");
    assert_safe(&run);
    assert_calls(&run, &format!("{PROOF_PREFIX},B!E,B!E"), 2, 2);
}

/// The deadline is exhausted after an ESRCH probe: the budget error still escapes, and the probe's result is not accepted.
#[test]
fn post_signal_deadline_after_an_esrch_probe_beats_gone() {
    let run = run_case("post-deadline-after-probe");
    assert_result(&run, "threw");
    assert_thrown(&run, "E", "none");
    assert_safe(&run);
    assert_calls(&run, &format!("{PROOF_PREFIX},B,K!ESRCH,B!E,B!E"), 2, 3);
}

/// A timed-out first attempt and a final row share the retry budget; a captured native ESRCH on the mocked probe returns gone.
#[test]
fn post_signal_mixed_timeout_then_final_row_is_gone_when_the_probe_says_esrch() {
    let run = run_case("post-mixed-timeout-then-row");
    assert_result(&run, "gone");
    assert_safe(&run);
    assert_calls(
        &run,
        "B,K,B2000,X:timeout:2000,B,B,K,B2000,X:success:2000,B,B,B,K!ESRCH,B",
        2,
        3,
    );
}

/// A row first and a timed-out final attempt: the final timeout is not eligible, so the timeout escapes with no probe.
#[test]
fn post_signal_final_timeout_after_a_row_is_excluded_and_escapes_unchanged() {
    let run = run_case("post-mixed-row-then-timeout");
    assert_result(&run, "threw");
    assert_thrown(&run, "X2", "C2");
    assert_safe(&run);
    assert_calls(
        &run,
        "B,K,B2000,X:success:2000,B,B,B,K,B2000,X:timeout:2000,B,B",
        2,
        2,
    );
}

/// A final exit is excluded: the ordinary liveness check runs and the exit escapes with no extra probe.
#[test]
fn post_signal_final_exit_is_excluded_and_escapes_unchanged() {
    let run = run_case("post-exit-final");
    assert_result(&run, "threw");
    assert_thrown(&run, "X2", "C2");
    assert_safe(&run);
    assert_calls(
        &run,
        "B,K,B2000,X:success:2000,B,B,B,K,B2000,X:exit1:2000,B,K,B",
        2,
        3,
    );
}

/// An empty final output is not a branded row: no proof probe, and the unchanged unreadable-row failure escapes.
#[test]
fn post_signal_empty_final_output_is_excluded_from_the_probe() {
    let run = run_case("post-empty-final");
    assert_result(&run, "threw");
    assert_safe(&run);
    assert_calls(&run, PERSISTENT, 2, 2);
}

/// A row-shaped Error from the child that the module did not brand is not eligible: no proof probe, the error escapes.
#[test]
fn post_signal_forged_row_error_from_a_child_is_excluded_from_the_probe() {
    let run = run_case("post-forged-error");
    assert_result(&run, "threw");
    assert_eq!(
        run.get("thrown"),
        Some("F"),
        "the forged Error was not the one that escaped"
    );
    assert_safe(&run);
    assert_calls(&run, "B,K,B2000,X:forged:2000,B,K,B", 1, 2);
}

/// A changed identity on the final attempt is an inconsistency, not a branded row: no fallback probe runs.
#[test]
fn post_signal_inconsistent_identity_after_a_row_gets_no_fallback_probe() {
    let run = run_case("post-stamp-inconsistent");
    assert_result(&run, "threw");
    assert_eq!(
        run.get("thrown_shape"),
        Some("other"),
        "the inconsistency was reported as an unreadable row"
    );
    assert_safe(&run);
    assert_calls(
        &run,
        "B,K,B2000,X:success:2000,B,B2000,X:success:2000,B,B,B,K,B2000,X:success:2000,B,B,B",
        3,
        2,
    );
}

/// A fresh coherent pair on the retry is live: the proof path is never reached, so its probe is not made.
#[test]
fn post_signal_fresh_pair_after_a_row_stays_live_without_a_probe() {
    let run = run_case("post-fresh-pair-no-probe");
    assert_result(&run, "live");
    assert_fresh_identity(&run);
    assert_safe(&run);
    assert_calls(
        &run,
        "B,K,B2000,X:success:2000,B,B2000,X:success:2000,B,B,B,K,B2000,X:success:2000,B,B2000,X:success:2000,B,B",
        4,
        2,
    );
}

/// Forwarding through the real process_identity, with its OS calls mocked: the post-signal option reaches the snapshot,
/// so the mocked probe's captured native ESRCH makes identity return gone for the branded final row.
#[test]
fn identity_forwards_the_post_signal_option_so_the_branded_row_resolves_gone() {
    let run = run_case("identity-post-absent");
    assert_result(&run, "gone");
    assert_safe(&run);
    assert_calls(&run, &format!("{PROOF_PREFIX},B,K!ESRCH,B"), 2, 3);
}

/// Default guard: process_identity called without the option retains the row failure and makes no extra proof probe.
#[test]
fn identity_without_the_option_keeps_the_original_row_failure_and_no_probe() {
    let run = run_case("identity-default");
    assert_result(&run, "threw");
    assert_original_row_error(&run);
    assert_safe(&run);
    assert_calls(&run, PERSISTENT, 2, 2);
}

/// Without the explicit post-signal option the same branded final row gets no probe, the default contract.
#[test]
fn post_signal_option_false_on_the_branded_final_row_gets_no_probe() {
    let run = run_case("post-initial-pass-false");
    assert_result(&run, "threw");
    assert_original_row_error(&run);
    assert_safe(&run);
    assert_calls(&run, PERSISTENT, 2, 2);
}

/// The annotation names the post-signal probe's outcome as `probe=<want>`, the word right after the bare `code=` token,
/// and still fits one stop line with no secret.
fn assert_probe(run: &RevalRun, want: &str) {
    assert_annotation(run, "probe", want);
    let words: Vec<&str> = run.annotation().split_whitespace().collect();
    let after_code = words
        .iter()
        .position(|word| word.starts_with("code="))
        .and_then(|at| words.get(at + 1));
    assert_eq!(
        after_code,
        Some(&format!("probe={want}").as_str()),
        "probe={want} is not the token right after code="
    );
    assert_safe(run);
}

/// Without the post-signal option the branded final row never reaches the proof path: not-eligible.
#[test]
fn probe_outcome_not_eligible_without_the_post_signal_option() {
    assert_probe(&run_case("post-initial-pass-false"), "not-eligible");
}

/// A default lookup that throws (no option, persistent unmatched rows) never reaches the proof path: not-eligible.
#[test]
fn probe_outcome_not_eligible_on_a_default_lookup_that_throws() {
    assert_probe(&run_case("persistent-lower"), "not-eligible");
}

/// The eligible path whose budget check before the probe throws: the probe is never made, not-reached-deadline.
#[test]
fn probe_outcome_not_reached_deadline_when_the_budget_fails_before_the_probe() {
    assert_probe(&run_case("post-deadline-before-probe"), "not-reached-deadline");
}

/// The proof probe answers alive and the original row Error escapes: alive.
#[test]
fn probe_outcome_alive_when_the_proof_probe_does_not_throw() {
    assert_probe(&run_case("post-probe-alive"), "alive");
}

/// A native ESRCH from the probe, then the deadline wins after it: the escaping budget Error names esrch-native.
#[test]
fn probe_outcome_esrch_native_when_the_deadline_wins_after_the_probe() {
    assert_probe(&run_case("post-deadline-after-probe"), "esrch-native");
}

/// A forged ESRCH (code only, no native syscall or errno): esrch-non-native.
#[test]
fn probe_outcome_esrch_non_native_for_a_forged_esrch() {
    assert_probe(&run_case("post-probe-forged-esrch"), "esrch-non-native");
}

/// EPERM from the proof probe: eperm.
#[test]
fn probe_outcome_eperm_for_an_eperm_probe() {
    assert_probe(&run_case("post-probe-eperm"), "eperm");
}

/// EACCES from the proof probe is outside the named codes: other.
#[test]
fn probe_outcome_other_for_an_eacces_probe() {
    assert_probe(&run_case("post-probe-eacces"), "other");
}

/// An unknown errno code from the proof probe: other.
#[test]
fn probe_outcome_other_for_an_unknown_code_probe() {
    assert_probe(&run_case("post-probe-unknown"), "other");
}

/// An Error whose message alone reads ESRCH, with no code: other.
#[test]
fn probe_outcome_other_for_a_message_only_esrch_probe() {
    assert_probe(&run_case("post-probe-message-only"), "other");
}
