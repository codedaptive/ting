//! Scripted budget, diagnostic association and signal routing checks.
#[path = "snapshot_assoc_run.rs"]
mod snapshot_assoc_run;
#[path = "snapshot_assoc_stop.rs"]
mod snapshot_assoc_stop;
#[path = "snapshot_diag_fields.rs"]
mod snapshot_diag_fields;
#[path = "snapshot_diag_cap_tests.rs"]
mod snapshot_diag_cap_tests;
#[path = "diagnostic_allocation.rs"]
mod allocation;
#[path = "diagnostic_deadlines.rs"]
mod deadlines;
#[path = "diagnostic_children.rs"]
mod children;
#[path = "diagnostic_routing.rs"]
mod routing;
#[path = "diagnostic_budget.rs"]
mod budget;

use crate::test_dir::TestDir;
use snapshot_assoc_run::{run_case, AssocRun};
use snapshot_assoc_stop::{run_scenario, run_stop, StopRun};
use snapshot_diag_fields::{assert_field, assert_no_secrets, assert_one_bounded_line, snippet};

/// The room an annotation has on one 2048-byte stop line: the `fork: stop unproven: role=… phase=… ` prefix (about 80
/// bytes) and the terminating newline come off the top.
const ANNOTATION_MAX: usize = 1960;

/// A one-line check counts the newline console.error adds: 2047 bytes plus it is at the bound, 2048 bytes plus it is past.
#[test]
fn bounded_line_check_counts_the_terminating_newline() {
    assert_one_bounded_line(&format!("{}\n", "x".repeat(2047)));
    let over = format!("{}\n", "x".repeat(2048));
    let accepted = std::panic::catch_unwind(|| assert_one_bounded_line(&over)).is_ok();
    assert!(
        !accepted,
        "a 2048-byte line plus its newline (2049 bytes emitted) passed the one-line bound"
    );
}

/// The Error that escaped and the scripted calls that led to it. Asserted before any diagnostic field, so a failure
/// here means the fixture did not take the path it names.
fn assert_script(
    run: &AssocRun,
    thrown: &str,
    budget_calls: usize,
    exec_calls: usize,
    sequence: &str,
) {
    assert_eq!(
        run.get("sequence"),
        Some(sequence),
        "the scripted call sequence changed"
    );
    assert_eq!(
        run.get("thrown"),
        Some(thrown),
        "the wrong Error escaped process_snapshot"
    );
    assert_eq!(
        run.get("budget_calls"),
        Some(budget_calls.to_string().as_str()),
        "the budget call count changed"
    );
    assert_eq!(
        run.get("exec_calls"),
        Some(exec_calls.to_string().as_str()),
        "the ps invocation count changed"
    );
}

/// The annotation carries no secret marker and fits the room one stop line leaves for it.
fn assert_annotation_safe(annotation: &str) {
    assert_no_secrets(annotation);
    assert!(
        annotation.len() <= ANNOTATION_MAX,
        "the annotation is {} bytes, more than the {ANNOTATION_MAX} one stop line leaves room for: {}",
        annotation.len(),
        snippet(annotation)
    );
}

/// One invocation group, `current` or `last`: its invocation, cap_ms, child_elapsed_ms, outcome, status, signal and code,
/// in that order. `none` is the value for a field that does not apply.
fn assert_group(annotation: &str, prefix: &str, want: [&str; 7]) {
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
        assert_field(annotation, &format!("{prefix}_{key}"), value);
    }
}

/// An injected identity failure ends the stop at identity question `at`. The stop asks no later question, sends the
/// signals its stage implies, and kills only synthetic pids.
fn assert_injected_at(stop: &StopRun, at: u32, term: u32, kill: u32) {
    let at_text = at.to_string();
    assert_eq!(
        stop.fact("injected"),
        Some(at_text.as_str()),
        "no failure was injected at identity question {at}"
    );
    assert_eq!(
        stop.fact("identity_calls"),
        Some(at_text.as_str()),
        "the stop asked identity questions after the injected failure"
    );
    assert_eq!(
        stop.fact("signal_term"),
        Some(term.to_string().as_str()),
        "the SIGTERM count"
    );
    assert_eq!(
        stop.fact("signal_kill"),
        Some(kill.to_string().as_str()),
        "the SIGKILL count"
    );
    assert_eq!(
        stop.fact("other_signals"),
        Some("0"),
        "a signal other than TERM or KILL was sent"
    );
    assert_eq!(
        stop.fact("kill_targets_synthetic"),
        Some("true"),
        "a kill named a pid that is not synthetic"
    );
    assert_eq!(
        stop.fact("stop_lines"),
        Some("1"),
        "the stop did not write exactly one failure line"
    );
}
