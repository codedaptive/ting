//! Stop diagnostics for `tool/fork.sh stop` when an identity lookup fails (tool/process_snapshot.mjs and
//! tool/stop_owned.mjs). The failure is one line of at most 2 KiB. It names the failing stage's role and phase, the
//! failure kind and status, current/last exec-API invocations, their caps and synchronous intervals, the whole lookup's
//! duration and attempt, and the shape of ps output rather than its text. Diagnostics do not confer retry or signal authority.
//! Adapter cases use real local server/builder processes and a scripted ps fixture. The tracing preload is adapter-only:
//! the server/builder environment participates in identity proof and Darwin `ps -E` includes it in the process row.
//! Association cases mock the OS calls;
//! stop-routing cases model identity and intercept every signal. Those cases do not prove physical process exit.
#[path = "snapshot_assoc_run.rs"]
mod snapshot_assoc_run;
#[path = "snapshot_assoc_stop.rs"]
mod snapshot_assoc_stop;
#[path = "snapshot_diag_attempt.rs"]
mod snapshot_diag_attempt;
#[path = "snapshot_diag_attempt_tests.rs"]
pub(in crate::cleanup) mod snapshot_diag_attempt_tests;
#[path = "snapshot_diag_fields.rs"]
mod snapshot_diag_fields;
#[path = "snapshot_diag_fixture.rs"]
mod snapshot_diag_fixture;
#[path = "snapshot_diag_trace.rs"]
mod snapshot_diag_trace;
#[path = "snapshot_diag_cap_tests.rs"]
pub(in crate::cleanup) mod snapshot_diag_cap_tests;

use crate::cleanup::fork_stop_tests::{adapter, clock, TEST_PS_CAP_MS};
use crate::cleanup::{is_alive, run_sh, set_var, Reaper};
use crate::test_dir::TestDir;

use snapshot_assoc_run::{run_case, AssocRun};
use snapshot_assoc_stop::{run_scenario, run_stop, StopRun};
use snapshot_diag_fields::{
    assert_field, assert_no_secrets, assert_one_bounded_line, assert_timing, snippet,
};
use snapshot_diag_attempt::answered_attempt;
use snapshot_diag_fixture::{
    malformed_row, setup, start_pair, stderr_with_secrets, target_stage,
};

/// The room an annotation has on one 2048-byte stop line: the `fork: stop unproven: role=… phase=… ` prefix (about 80
/// bytes) and the terminating newline come off the top.
const ANNOTATION_MAX: usize = 1960;

fn stop_hides_an_untrusted_state_path_when_root_validation_fails() {
    let root = TestDir::new("snapshot-diag-root-path");
    let diag = setup(&root.path);
    let state = root.path.join(snapshot_diag_fields::SECRET_ENV);
    std::fs::write(&state, "not a directory").unwrap();
    let mut env = diag.env.clone();
    set_var(&mut env, "PARITY_STATE", &state.display().to_string());
    let stop = run_sh(&adapter(), &["fork", "stop"], &env);
    assert_eq!(
        stop.code, 1,
        "an invalid state directory did not fail closed"
    );
    assert_eq!(
        diag.calls(),
        0,
        "root validation performed a process lookup"
    );
    assert_no_secrets(&stop.stderr);
    assert_one_bounded_line(&stop.stderr);
    assert_field(&stop.stderr, "kind", "generic");
}

fn stop_hides_untrusted_pid_json_when_record_validation_fails() {
    let root = TestDir::new("snapshot-diag-pid-json");
    let diag = setup(&root.path);
    std::fs::write(
        diag.state.join("server.pid"),
        snapshot_diag_fields::SECRET_HEADER,
    )
    .unwrap();
    let stop = run_sh(&adapter(), &["fork", "stop"], &diag.env);
    assert_eq!(stop.code, 1, "an invalid PID record did not fail closed");
    assert_eq!(
        diag.calls(),
        0,
        "an invalid PID record performed a process lookup"
    );
    assert_no_secrets(&stop.stderr);
    assert_one_bounded_line(&stop.stderr);
    assert_field(&stop.stderr, "role", "server");
    assert_field(&stop.stderr, "phase", "initial");
    assert_field(&stop.stderr, "kind", "generic");
}

// slow: teardown may wait up to the 60 s fixture hang guard on a starved host.
fn stop_names_an_empty_successful_ps_output_by_shape() {
    empty_ps_output_case(false);
}

// slow: the held first attempt spends the 10 s test ps cap before the retry answers.
// slow: teardown may wait up to the 60 s fixture hang guard on a starved host.
#[test]
fn stop_names_an_empty_ps_output_by_shape_on_the_retry_after_a_first_attempt_held_past_the_cap() {
    empty_ps_output_case(true);
}

fn empty_ps_output_case(held_first: bool) {
    let root = TestDir::new("snapshot-diag-empty");
    let diag = setup(&root.path);
    let (server, builder) = start_pair(&root.path, &diag, "respond", "respond");
    let _reaped = Reaper {
        root: root.path.clone(),
    };
    diag.script("", "", 0);
    if held_first {
        diag.hold(1);
    }
    let path = clock("snapshot_diag_clock.mjs");
    let stop = run_sh(
        &adapter(),
        &["fork", "stop", "--test-clock", path.to_str().unwrap()],
        &snapshot_diag_trace::traced(&diag),
    );
    assert_eq!(
        stop.code,
        1,
        "an empty ps output did not fail the stop: {}",
        snippet(&stop.stderr)
    );
    assert!(
        is_alive(server) && is_alive(builder),
        "an empty ps output signalled a run-owned process (pids {server}, {builder})"
    );
    // Accept a retry only when the trace proves the first hit the cap and neither fixture recorded SIGTERM.
    let trace = diag.ps_trace();
    let answered = answered_attempt(&trace, &diag.state, TEST_PS_CAP_MS);
    assert_eq!(trace.lines().count(), usize::try_from(answered).unwrap(), "ps trace:\n{trace}");
    // A shell killed at the cap can die before logging, so logged calls can be fewer than traced invocations.
    assert!(
        (1..=usize::try_from(answered).unwrap()).contains(&diag.calls()),
        "lookups:\n{}\nps trace:\n{trace}",
        diag.lookups()
    );
    if held_first {
        assert_eq!(answered, 2, "ps trace:\n{trace}");
        assert_eq!(diag.calls(), 2, "the held call logs before it holds");
    }
    assert_no_secrets(&stop.stderr);
    assert_one_bounded_line(&stop.stderr);
    assert_field(&stop.stderr, "role", "server");
    assert_field(&stop.stderr, "phase", "initial");
    assert_field(&stop.stderr, "kind", "unreadable-row");
    assert_field(&stop.stderr, "output", "empty");
    assert_field(&stop.stderr, "attempt", &format!("{answered}/2"));
    assert_timing(&stop.stderr);
}

// slow: teardown may wait up to the 60 s fixture hang guard on a starved host.
fn stop_names_a_nonempty_unmatched_ps_row_by_shape_and_hides_its_text() {
    let root = TestDir::new("snapshot-diag-malformed");
    let diag = setup(&root.path);
    let (server, builder) = start_pair(&root.path, &diag, "respond", "respond");
    let _reaped = Reaper {
        root: root.path.clone(),
    };
    diag.script(&malformed_row(), "", 0);
    let path = clock("snapshot_diag_clock.mjs");
    let stop = run_sh(
        &adapter(),
        &["fork", "stop", "--test-clock", path.to_str().unwrap()],
        &diag.env,
    );
    assert_eq!(
        stop.code,
        1,
        "a malformed ps row did not fail the stop: {}",
        snippet(&stop.stderr)
    );
    assert!(
        is_alive(server) && is_alive(builder),
        "a malformed ps row signalled a run-owned process (pids {server}, {builder})"
    );
    assert_eq!(
        diag.calls(),
        2,
        "a malformed ps row was not retried exactly once"
    );
    assert_no_secrets(&stop.stderr);
    assert_one_bounded_line(&stop.stderr);
    assert_field(&stop.stderr, "role", "server");
    assert_field(&stop.stderr, "phase", "initial");
    assert_field(&stop.stderr, "kind", "unreadable-row");
    assert_field(&stop.stderr, "output", "nonempty");
    assert_field(&stop.stderr, "lines", "1");
    assert_field(&stop.stderr, "row", "unmatched");
    assert_field(&stop.stderr, "attempt", "2/2");
    assert_timing(&stop.stderr);
}

// slow: teardown may wait up to the 60 s fixture hang guard on a starved host.
fn stop_names_a_failing_ps_child_by_status_and_hides_its_stderr() {
    failing_ps_child_case(false);
}

// slow: the held first attempt spends the 10 s test ps cap before the retry answers.
// slow: teardown may wait up to the 60 s fixture hang guard on a starved host.
#[test]
fn stop_names_a_failing_ps_child_by_status_on_the_retry_after_a_first_attempt_held_past_the_cap() {
    failing_ps_child_case(true);
}

fn failing_ps_child_case(held_first: bool) {
    let root = TestDir::new("snapshot-diag-exit");
    let diag = setup(&root.path);
    let (server, builder) = start_pair(&root.path, &diag, "respond", "respond");
    let _reaped = Reaper {
        root: root.path.clone(),
    };
    diag.script("", &stderr_with_secrets(), 1);
    if held_first {
        diag.hold(1);
    }
    let path = clock("snapshot_diag_clock.mjs");
    let stop = run_sh(
        &adapter(),
        &["fork", "stop", "--test-clock", path.to_str().unwrap()],
        &snapshot_diag_trace::traced(&diag),
    );
    assert_eq!(
        stop.code,
        1,
        "a failing ps child did not fail the stop: {}",
        snippet(&stop.stderr)
    );
    assert!(
        is_alive(server) && is_alive(builder),
        "a failing ps child signalled a run-owned process (pids {server}, {builder})"
    );
    // Accept a retry only when the trace proves the first hit the cap and neither fixture recorded SIGTERM.
    let trace = diag.ps_trace();
    let answered = answered_attempt(&trace, &diag.state, TEST_PS_CAP_MS);
    assert_eq!(trace.lines().count(), usize::try_from(answered).unwrap(), "ps trace:\n{trace}");
    // A shell killed at the cap can die before logging, so logged calls can be fewer than traced invocations.
    assert!(
        (1..=usize::try_from(answered).unwrap()).contains(&diag.calls()),
        "lookups:\n{}\nps trace:\n{trace}",
        diag.lookups()
    );
    if held_first {
        assert_eq!(answered, 2, "ps trace:\n{trace}");
        assert_eq!(diag.calls(), 2, "the held call logs before it holds");
    }
    assert_no_secrets(&stop.stderr);
    assert!(
        !stop.stderr.contains("Command failed") && !stop.stderr.contains("lstart="),
        "the stop failure names the ps command: {}",
        snippet(&stop.stderr)
    );
    assert_one_bounded_line(&stop.stderr);
    assert_field(&stop.stderr, "role", "server");
    assert_field(&stop.stderr, "phase", "initial");
    assert_field(&stop.stderr, "kind", "exit");
    assert_field(&stop.stderr, "status", "1");
    assert_field(&stop.stderr, "signal", "none");
    assert_field(&stop.stderr, "attempt", &format!("{answered}/2"));
    assert_timing(&stop.stderr);
}

// slow: each lookup holds its ps child to the 2 s cap, so one stop spends two caps (about 4 s) before it fails.
// slow: teardown may wait up to the 60 s fixture hang guard on a starved host.
#[test]
fn stop_names_a_timed_out_ps_child_with_its_cap_signal_and_both_attempts() {
    let root = TestDir::new("snapshot-diag-timeout");
    let diag = setup(&root.path);
    let (server, builder) = start_pair(&root.path, &diag, "respond", "respond");
    let _reaped = Reaper {
        root: root.path.clone(),
    };
    let mut env = diag.env.clone();
    set_var(&mut env, "SNAP_DIAG_MODE", "timeout");
    let stop = run_sh(&adapter(), &["fork", "stop"], &env);
    assert_eq!(
        stop.code,
        1,
        "a timed-out ps child did not fail the stop: {}",
        snippet(&stop.stderr)
    );
    assert!(
        is_alive(server) && is_alive(builder),
        "a timed-out ps child signalled a run-owned process (pids {server}, {builder})"
    );
    assert_eq!(
        diag.calls(),
        2,
        "a timed-out lookup was not retried exactly once"
    );
    assert_no_secrets(&stop.stderr);
    assert_one_bounded_line(&stop.stderr);
    assert_field(&stop.stderr, "role", "server");
    assert_field(&stop.stderr, "phase", "initial");
    assert_field(&stop.stderr, "kind", "timeout");
    assert_field(&stop.stderr, "code", "ETIMEDOUT");
    assert_field(&stop.stderr, "signal", "SIGKILL");
    assert_field(&stop.stderr, "cap_ms", "2000");
    assert_field(&stop.stderr, "attempt", "2/2");
    assert_timing(&stop.stderr);
}

// slow: teardown may wait up to the 60 s fixture hang guard on a starved host.
fn stop_names_the_post_term_stage_of_a_server_that_keeps_running() {
    let root = TestDir::new("snapshot-diag-post-term");
    let diag = setup(&root.path);
    let (server, builder) = start_pair(&root.path, &diag, "ignore", "respond");
    let _reaped = Reaper {
        root: root.path.clone(),
    };
    let mark = diag.state.join("server.term");
    let mut env = diag.env.clone();
    target_stage(&mut env, server, &mark);
    diag.script("", &stderr_with_secrets(), 1);
    let path = clock("snapshot_diag_clock.mjs");
    let stop = run_sh(
        &adapter(),
        &["fork", "stop", "--test-clock", path.to_str().unwrap()],
        &env,
    );
    assert_eq!(
        stop.code,
        1,
        "a server that kept running after TERM did not fail the stop: {}",
        snippet(&stop.stderr)
    );
    assert!(mark.exists(), "the server was never sent SIGTERM");
    assert!(
        is_alive(server) && is_alive(builder),
        "a stop that failed after TERM signalled a run-owned process (pids {server}, {builder})"
    );
    assert_no_secrets(&stop.stderr);
    assert_one_bounded_line(&stop.stderr);
    assert_field(&stop.stderr, "role", "server");
    assert_field(&stop.stderr, "phase", "post-SIGTERM");
    assert_field(&stop.stderr, "kind", "exit");
    assert_field(&stop.stderr, "status", "1");
    assert_timing(&stop.stderr);
}

// slow: teardown may wait up to the 60 s fixture hang guard on a starved host.
fn stop_names_the_builder_stage_when_its_first_lookup_fails() {
    let root = TestDir::new("snapshot-diag-builder");
    let diag = setup(&root.path);
    let (server, builder) = start_pair(&root.path, &diag, "respond", "respond");
    let _reaped = Reaper {
        root: root.path.clone(),
    };
    // The server's pid file already exists, so the builder's lookups fail from the first one.
    let mut env = diag.env.clone();
    target_stage(&mut env, builder, &diag.state.join("server.pid"));
    diag.script("", &stderr_with_secrets(), 1);
    let path = clock("snapshot_diag_clock.mjs");
    let stop = run_sh(
        &adapter(),
        &["fork", "stop", "--test-clock", path.to_str().unwrap()],
        &env,
    );
    assert_eq!(
        stop.code,
        1,
        "a builder whose first lookup failed did not fail the stop: {}",
        snippet(&stop.stderr)
    );
    assert!(
        is_alive(server) && is_alive(builder),
        "a builder whose first lookup failed left a run-owned process unstopped or signalled (pids {server}, {builder})"
    );
    assert_no_secrets(&stop.stderr);
    assert_one_bounded_line(&stop.stderr);
    assert_field(&stop.stderr, "role", "builder");
    assert_field(&stop.stderr, "phase", "initial");
    assert_field(&stop.stderr, "kind", "exit");
    assert_field(&stop.stderr, "status", "1");
    assert_timing(&stop.stderr);
}

// slow: teardown may wait up to the 60 s fixture hang guard on a starved host.
fn stop_names_the_final_builder_stage_after_the_server_is_gone() {
    let root = TestDir::new("snapshot-diag-final-builder");
    let diag = setup(&root.path);
    let (server, builder) = start_pair(&root.path, &diag, "respond", "respond");
    let _reaped = Reaper {
        root: root.path.clone(),
    };
    let mark = diag.state.join("server.term");
    let mut env = diag.env.clone();
    target_stage(&mut env, builder, &mark);
    diag.script("", &stderr_with_secrets(), 1);
    let path = clock("snapshot_diag_clock.mjs");
    let stop = run_sh(
        &adapter(),
        &["fork", "stop", "--test-clock", path.to_str().unwrap()],
        &env,
    );
    assert_eq!(
        stop.code,
        1,
        "a final builder lookup that failed did not fail the stop: {}",
        snippet(&stop.stderr)
    );
    assert!(mark.exists(), "the server was never sent SIGTERM");
    assert!(
        !is_alive(server),
        "the server (pid {server}) still runs when the final builder lookup fails"
    );
    assert!(
        is_alive(builder),
        "the builder (pid {builder}) was signalled before its final lookup succeeded"
    );
    assert_no_secrets(&stop.stderr);
    assert_one_bounded_line(&stop.stderr);
    assert_field(&stop.stderr, "role", "final-builder");
    assert_field(&stop.stderr, "phase", "initial");
    assert_field(&stop.stderr, "kind", "exit");
    assert_field(&stop.stderr, "status", "1");
    assert_timing(&stop.stderr);
}

/// A well-formed darwin ps row for this run's own uid, whose command ends in a synthetic secret and carries no
/// environment: the stop must refuse the identity, and the failure must name the stage without repeating the row.
#[cfg(target_os = "macos")]
// slow: teardown may wait up to the 60 s fixture hang guard on a starved host.
fn stop_names_a_well_formed_row_that_fails_ownership_without_its_values() {
    use std::fs;
    use std::os::unix::fs::MetadataExt;

    use snapshot_diag_fields::SECRET_TAIL;

    let root = TestDir::new("snapshot-diag-ownership");
    let diag = setup(&root.path);
    let (server, builder) = start_pair(&root.path, &diag, "respond", "respond");
    let _reaped = Reaper {
        root: root.path.clone(),
    };
    let uid = fs::metadata(&root.path).unwrap().uid();
    let cli = diag
        .fork
        .join("dist/bin/codegraph.js")
        .display()
        .to_string();
    let row = format!(
        "Mon Nov  3 10:00:00 2026 {uid} S node {cli} hold server {} respond {SECRET_TAIL}",
        diag.state.display()
    );
    diag.script(&format!("{row}\n"), "", 0);
    let path = clock("snapshot_diag_clock.mjs");
    let stop = run_sh(
        &adapter(),
        &["fork", "stop", "--test-clock", path.to_str().unwrap()],
        &diag.env,
    );
    assert_eq!(
        stop.code,
        1,
        "an unprovable server identity did not fail the stop: {}",
        snippet(&stop.stderr)
    );
    assert!(
        is_alive(server) && is_alive(builder),
        "an unprovable server identity signalled a run-owned process (pids {server}, {builder})"
    );
    assert_no_secrets(&stop.stderr);
    assert!(
        !stop.stderr.contains(&cli),
        "the stop failure names the server's command path: {}",
        snippet(&stop.stderr)
    );
    assert_one_bounded_line(&stop.stderr);
    assert_field(&stop.stderr, "role", "server");
    assert_field(&stop.stderr, "phase", "initial");
}

/// A one-line check counts the newline console.error adds: 2047 bytes plus it is at the bound, 2048 bytes plus it is past.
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

/// Allocation runs out in the second observation of one attempt. That observation entered no child, so it names no
/// current invocation; the first observation's child is the last one, with its cap, measured interval and success.
fn association_allocation_exhaustion_after_a_first_observation_keeps_the_last_child_and_names_no_current_one(
) {
    let run = run_case("alloc-after-first");
    assert_script(
        &run,
        "E",
        6,
        1,
        "B,K,B2000,X:success:2000,B,B2000!E,B!E,B!E",
    );
    let annotation = run.annotation();
    assert_annotation_safe(annotation);
    assert_field(annotation, "kind", "deadline");
    assert_field(annotation, "observation", "second");
    assert_field(annotation, "attempt", "1/2");
    assert_group(annotation, "current", ["none"; 7]);
    assert_field(annotation, "last_observation", "first");
    assert_field(annotation, "last_attempt", "1/2");
    assert_group(
        annotation,
        "last",
        ["1", "2000", "7", "success", "0", "none", "none"],
    );
    assert_field(annotation, "cap_ms", "none");
    assert_field(annotation, "child_elapsed_ms", "none");
}

/// The first attempt's child times out and is retried; the retry's liveness check is the exhausted question. The
/// timed-out child stays the last one, and the liveness observation names no current invocation.
fn association_liveness_exhaustion_after_a_timed_out_first_attempt_keeps_that_child() {
    let run = run_case("timeout-then-liveness");
    assert_script(&run, "E", 5, 1, "B,K,B2000,X:timeout:2000,B,B!E,B!E");
    let annotation = run.annotation();
    assert_annotation_safe(annotation);
    assert_field(annotation, "kind", "deadline");
    assert_field(annotation, "observation", "liveness");
    assert_field(annotation, "attempt", "2/2");
    assert_group(annotation, "current", ["none"; 7]);
    assert_field(annotation, "last_observation", "first");
    assert_field(annotation, "last_attempt", "1/2");
    assert_group(
        annotation,
        "last",
        [
            "1",
            "2000",
            "2000",
            "timeout",
            "none",
            "SIGKILL",
            "ETIMEDOUT",
        ],
    );
    assert_field(annotation, "cap_ms", "none");
    assert_field(annotation, "child_elapsed_ms", "none");
}

/// The retry's allocation runs out after its liveness check passed: the retry names no current invocation, and the
/// first attempt's timed-out child remains the last one.
fn association_allocation_exhaustion_after_a_timed_out_first_attempt_keeps_that_child() {
    let run = run_case("timeout-then-allocation");
    assert_script(
        &run,
        "E",
        7,
        1,
        "B,K,B2000,X:timeout:2000,B,B,K,B2000!E,B!E,B!E",
    );
    let annotation = run.annotation();
    assert_annotation_safe(annotation);
    assert_field(annotation, "kind", "deadline");
    assert_field(annotation, "observation", "first");
    assert_field(annotation, "attempt", "2/2");
    assert_group(annotation, "current", ["none"; 7]);
    assert_field(annotation, "last_observation", "first");
    assert_field(annotation, "last_attempt", "1/2");
    assert_group(
        annotation,
        "last",
        [
            "1",
            "2000",
            "2000",
            "timeout",
            "none",
            "SIGKILL",
            "ETIMEDOUT",
        ],
    );
    assert_field(annotation, "cap_ms", "none");
    assert_field(annotation, "child_elapsed_ms", "none");
}

/// A successful ps child is followed by two budget failures: the post-exec check throws one Error and the catch's check
/// throws a different one, which wins. The success stays recorded as the last child's outcome.
fn association_post_exec_and_catch_deadlines_keep_the_successful_child_and_the_catch_error() {
    let run = run_case("success-then-post-and-catch");
    assert_script(&run, "B", 5, 1, "B,K,B2000,X:success:2000,B!A,B!B,B!B");
    let annotation = run.annotation();
    assert_annotation_safe(annotation);
    assert_field(annotation, "kind", "deadline");
    assert_field(annotation, "status", "none");
    assert_field(annotation, "signal", "none");
    assert_field(annotation, "code", "none");
    assert_field(annotation, "observation", "first");
    assert_field(annotation, "attempt", "1/2");
    assert_group(
        annotation,
        "current",
        ["1", "2000", "7", "success", "0", "none", "none"],
    );
    assert_field(annotation, "last_observation", "first");
    assert_field(annotation, "last_attempt", "1/2");
    assert_group(
        annotation,
        "last",
        ["1", "2000", "7", "success", "0", "none", "none"],
    );
}

/// A child that exits with status 1 is superseded by the catch's deadline: the deadline is the Error that escapes, and
/// the exit stays the recorded outcome of the child that ran.
fn association_catch_deadline_supersedes_a_child_exit_and_keeps_the_exit_as_its_outcome() {
    let run = run_case("exit-then-catch-deadline");
    assert_script(&run, "D", 4, 1, "B,K,B2000,X:exit1:2000,B!D,B!D");
    let annotation = run.annotation();
    assert_annotation_safe(annotation);
    assert_field(annotation, "kind", "deadline");
    assert_field(annotation, "status", "none");
    assert_field(annotation, "signal", "none");
    assert_field(annotation, "code", "none");
    assert_field(annotation, "observation", "first");
    assert_field(annotation, "attempt", "1/2");
    assert_group(
        annotation,
        "current",
        ["1", "2000", "5", "exit", "1", "none", "none"],
    );
    assert_field(annotation, "last_observation", "first");
    assert_field(annotation, "last_attempt", "1/2");
    assert_group(
        annotation,
        "last",
        ["1", "2000", "5", "exit", "1", "none", "none"],
    );
}

/// A child that times out is superseded by the catch's deadline: the deadline escapes, and the timeout with its code
/// and signal stays the recorded outcome of the child that ran.
fn association_catch_deadline_supersedes_a_child_timeout_and_keeps_the_timeout_as_its_outcome() {
    let run = run_case("timeout-then-catch-deadline");
    assert_script(&run, "D", 4, 1, "B,K,B2000,X:timeout:2000,B!D,B!D");
    let annotation = run.annotation();
    assert_annotation_safe(annotation);
    assert_field(annotation, "kind", "deadline");
    assert_field(annotation, "status", "none");
    assert_field(annotation, "signal", "none");
    assert_field(annotation, "code", "none");
    assert_field(annotation, "observation", "first");
    assert_field(annotation, "attempt", "1/2");
    assert_group(
        annotation,
        "current",
        [
            "1",
            "2000",
            "2000",
            "timeout",
            "none",
            "SIGKILL",
            "ETIMEDOUT",
        ],
    );
    assert_field(annotation, "last_observation", "first");
    assert_field(annotation, "last_attempt", "1/2");
    assert_group(
        annotation,
        "last",
        [
            "1",
            "2000",
            "2000",
            "timeout",
            "none",
            "SIGKILL",
            "ETIMEDOUT",
        ],
    );
}

/// Two timeouts are the permitted retry and no more: the second attempt's timeout is the Error that escapes, unchanged,
/// with its own cause, and the annotation names that second child as the last one.
fn association_second_timeout_escapes_unchanged_after_the_one_permitted_retry() {
    let run = run_case("timeout-twice");
    assert_script(
        &run,
        "X2",
        7,
        2,
        "B,K,B2000,X:timeout:2000,B,B,K,B2000,X:timeout:2000,B,B",
    );
    assert_eq!(
        run.get("thrown_cause"),
        Some("C2"),
        "the escaping timeout lost its own cause"
    );
    let annotation = run.annotation();
    assert_annotation_safe(annotation);
    assert_field(annotation, "kind", "timeout");
    assert_field(annotation, "status", "none");
    assert_field(annotation, "signal", "SIGKILL");
    assert_field(annotation, "code", "ETIMEDOUT");
    assert_field(annotation, "observation", "first");
    assert_field(annotation, "attempt", "2/2");
    assert_group(
        annotation,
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
    assert_field(annotation, "last_observation", "first");
    assert_field(annotation, "last_attempt", "2/2");
    assert_group(
        annotation,
        "last",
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

/// A child that exits with status 1 is not retried and not masked: the same Error escapes with its status and cause,
/// and the annotation names that child as the current and last invocation.
fn association_child_exit_escapes_unchanged_without_a_retry() {
    let run = run_case("exit-once");
    assert_script(&run, "X1", 4, 1, "B,K,B2000,X:exit1:2000,B,K,B");
    assert_eq!(
        run.get("thrown_cause"),
        Some("C1"),
        "the escaping exit lost its own cause"
    );
    let annotation = run.annotation();
    assert_annotation_safe(annotation);
    assert_field(annotation, "kind", "exit");
    assert_field(annotation, "status", "1");
    assert_field(annotation, "signal", "none");
    assert_field(annotation, "code", "none");
    assert_field(annotation, "observation", "first");
    assert_field(annotation, "attempt", "1/2");
    assert_group(
        annotation,
        "current",
        ["1", "2000", "5", "exit", "1", "none", "none"],
    );
    assert_field(annotation, "last_observation", "first");
    assert_field(annotation, "last_attempt", "1/2");
    assert_group(
        annotation,
        "last",
        ["1", "2000", "5", "exit", "1", "none", "none"],
    );
}

/// The stop's pre-SIGTERM identity question fails: the stop names the server's pre-SIGTERM stage, and no signal is sent.
fn stop_owned_names_the_pre_sigterm_stage_when_an_injected_identity_question_fails() {
    let root = TestDir::new("snapshot-assoc-pre-term");
    let stop = run_stop(&root.path, Some(3));
    assert_injected_at(&stop, 3, 0, 0);
    assert_no_secrets(&stop.stderr);
    assert_one_bounded_line(&stop.stderr);
    assert_field(&stop.stderr, "role", "server");
    assert_field(&stop.stderr, "phase", "pre-SIGTERM");
    assert_field(&stop.stderr, "kind", "generic");
}

/// The stop's pre-SIGKILL identity question fails after TERM was sent: the stop names the server's pre-SIGKILL stage.
fn stop_owned_names_the_pre_sigkill_stage_when_an_injected_identity_question_fails() {
    let root = TestDir::new("snapshot-assoc-pre-kill");
    let stop = run_stop(&root.path, Some(5));
    assert_injected_at(&stop, 5, 1, 0);
    assert_no_secrets(&stop.stderr);
    assert_one_bounded_line(&stop.stderr);
    assert_field(&stop.stderr, "role", "server");
    assert_field(&stop.stderr, "phase", "pre-SIGKILL");
    assert_field(&stop.stderr, "kind", "generic");
}

/// The stop's post-SIGKILL identity question fails after KILL was sent: the stop names the server's post-SIGKILL stage.
fn stop_owned_names_the_post_sigkill_stage_when_an_injected_identity_question_fails() {
    let root = TestDir::new("snapshot-assoc-post-kill");
    let stop = run_stop(&root.path, Some(6));
    assert_injected_at(&stop, 6, 1, 1);
    assert_no_secrets(&stop.stderr);
    assert_one_bounded_line(&stop.stderr);
    assert_field(&stop.stderr, "role", "server");
    assert_field(&stop.stderr, "phase", "post-SIGKILL");
    assert_field(&stop.stderr, "kind", "generic");
}

/// The post-signal option, per identity question in call order: T only for a post-TERM or post-KILL observation after
/// the signal call was attempted (and intercepted by the runner). Initial, pre-TERM, pre-KILL and final-builder questions are F.
fn assert_options(stop: &StopRun, want: &str) {
    assert_eq!(
        stop.fact("identity_options"),
        Some(want),
        "the post-signal option reached the identity questions differently"
    );
}

/// Scripted routing: the server's pre-KILL precheck sees it gone, so no KILL is sent, yet its post-KILL observation still
/// runs. That observation must not carry the option. The builder's TERM reaches the intercepted process.kill.
fn stop_routes_the_option_only_to_observations_after_a_real_term_or_kill_attempt() {
    let root = TestDir::new("snapshot-assoc-precheck-gone");
    let stop = run_scenario(&root.path, "precheck-gone-no-attempt");
    assert_options(&stop, "F,F,F,T,F,F,F,F,T");
    assert_eq!(
        stop.fact("signal_term"),
        Some("2"),
        "the TERM count for two real TERM attempts"
    );
    assert_eq!(
        stop.fact("signal_kill"),
        Some("0"),
        "a KILL was sent after a precheck saw the process gone"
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
}

/// A pre-TERM precheck that sees the server gone sends no TERM, and its post-TERM observation carries no option.
fn stop_withholds_the_option_from_a_post_term_observation_that_sent_no_term() {
    let root = TestDir::new("snapshot-assoc-pre-term-gone");
    let stop = run_scenario(&root.path, "precheck-gone-before-term");
    assert_options(&stop, "F,F,F,F,F,F,T");
    assert_eq!(
        stop.fact("signal_term"),
        Some("1"),
        "only the builder's real TERM may be counted"
    );
    assert_eq!(stop.fact("signal_kill"), Some("0"), "a KILL was sent");
}

/// KILL reaches the intercepted process.kill, and the post-KILL question that fails after it carries the option. The failure stays one
/// bounded line naming that stage, with no secret.
fn stop_routes_the_option_to_a_post_kill_question_after_the_kill_attempt() {
    let root = TestDir::new("snapshot-assoc-post-kill-routed");
    let stop = run_scenario(&root.path, "post-kill-after-attempt");
    assert_options(&stop, "F,F,F,T,F,T");
    assert_eq!(stop.fact("signal_kill"), Some("1"), "the KILL attempt");
    assert_no_secrets(&stop.stderr);
    assert_one_bounded_line(&stop.stderr);
    assert_field(&stop.stderr, "role", "server");
    assert_field(&stop.stderr, "phase", "post-SIGKILL");
    assert_field(&stop.stderr, "kind", "generic");
}

/// A scripted ESRCH from the intercepted first TERM still counts as an attempt: its post-TERM observation carries the option.
fn stop_counts_a_native_esrch_term_as_an_attempt_for_its_post_observation() {
    let root = TestDir::new("snapshot-assoc-native-esrch-term");
    let stop = run_scenario(&root.path, "native-esrch-term");
    assert_options(&stop, "F,F,F,T,F,F,T");
    assert_eq!(
        stop.fact("signal_term"),
        Some("2"),
        "the ESRCH TERM was not counted as an attempt"
    );
    assert_eq!(stop.fact("signal_kill"), Some("0"), "a KILL was sent");
}

/// The injected pre-KILL question follows an intercepted TERM attempt, but the pre-KILL question itself carries no option.
fn stop_withholds_the_option_from_an_injected_pre_kill_question() {
    let root = TestDir::new("snapshot-assoc-injected-pre-kill-option");
    let stop = run_stop(&root.path, Some(5));
    assert_options(&stop, "F,F,F,T,F");
}

/// The injected post-KILL question follows an intercepted KILL attempt, and it carries the option.
fn stop_carries_the_option_on_an_injected_post_kill_question_after_the_kill() {
    let root = TestDir::new("snapshot-assoc-injected-post-kill-option");
    let stop = run_stop(&root.path, Some(6));
    assert_options(&stop, "F,F,F,T,F,T");
}

/// The runner's printed facts, one `key=value` line each.
struct BudgetFacts(String);

impl BudgetFacts {
    fn get(&self, key: &str) -> Option<&str> {
        let prefix = format!("{key}=");
        self.0
            .lines()
            .find_map(|line| line.strip_prefix(prefix.as_str()))
    }
}

/// Runs `fixtures/stop_budget_runner.mjs` against the real tool/stop_budget.mjs and returns its `key=value` lines.
fn budget_facts(mode: &str) -> BudgetFacts {
    let tests = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/parity");
    let output = std::process::Command::new("node")
        .arg(tests.join("cleanup/fixtures/stop_budget_runner.mjs"))
        .arg(tests.join("tool/stop_budget.mjs"))
        .arg(mode)
        .output()
        .expect("node runs");
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    assert!(
        output.status.success() && stdout.contains("total="),
        "the budget runner did not finish {mode}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    BudgetFacts(stdout)
}

/// The production default stays 20 s on the default clock (the global performance.now), each call capped by its
/// argument, and an exhausted budget throws the message process_snapshot classifies as kind=deadline.
fn stop_budget_defaults_to_twenty_seconds_on_performance_now_and_throws_once_exhausted() {
    let virtual_clock = budget_facts("virtual");
    let pins = [
        ("total", "20000"),
        ("capped", "2000"),
        ("explicit", "5000"),
        ("last", "1"),
        ("last_capped", "1"),
        ("under_one", "stop deadline exhausted"),
        ("expired", "stop deadline exhausted"),
    ];
    for (key, want) in pins {
        assert_eq!(
            virtual_clock.get(key),
            Some(want),
            "stop_budget() on the default clock: {key} is not {want}"
        );
    }
    let real = budget_facts("real");
    let total = real.get("total").and_then(|value| value.parse::<u64>().ok());
    // No lower bound: the remaining real-clock budget depends on host load; the exact 20000 is pinned on the
    // virtual clock above.
    assert!(
        matches!(total, Some(ms) if ms <= 20000),
        "stop_budget() on the real performance.now starts above 20000 ms or reads no total: {total:?}"
    );
    assert_eq!(
        real.get("capped"),
        Some("2000"),
        "a fresh real-clock budget does not cap a call at 2000 ms"
    );
}

case_table! {
    stop_hides_an_untrusted_state_path_when_root_validation_fails,
    stop_hides_untrusted_pid_json_when_record_validation_fails,
    stop_names_an_empty_successful_ps_output_by_shape,
    stop_names_a_nonempty_unmatched_ps_row_by_shape_and_hides_its_text,
    stop_names_a_failing_ps_child_by_status_and_hides_its_stderr,
    stop_names_the_post_term_stage_of_a_server_that_keeps_running,
    stop_names_the_builder_stage_when_its_first_lookup_fails,
    stop_names_the_final_builder_stage_after_the_server_is_gone,
    #[cfg(target_os = "macos")]
    stop_names_a_well_formed_row_that_fails_ownership_without_its_values,
    bounded_line_check_counts_the_terminating_newline,
    association_allocation_exhaustion_after_a_first_observation_keeps_the_last_child_and_names_no_current_one,
    association_liveness_exhaustion_after_a_timed_out_first_attempt_keeps_that_child,
    association_allocation_exhaustion_after_a_timed_out_first_attempt_keeps_that_child,
    association_post_exec_and_catch_deadlines_keep_the_successful_child_and_the_catch_error,
    association_catch_deadline_supersedes_a_child_exit_and_keeps_the_exit_as_its_outcome,
    association_catch_deadline_supersedes_a_child_timeout_and_keeps_the_timeout_as_its_outcome,
    association_second_timeout_escapes_unchanged_after_the_one_permitted_retry,
    association_child_exit_escapes_unchanged_without_a_retry,
    stop_owned_names_the_pre_sigterm_stage_when_an_injected_identity_question_fails,
    stop_owned_names_the_pre_sigkill_stage_when_an_injected_identity_question_fails,
    stop_owned_names_the_post_sigkill_stage_when_an_injected_identity_question_fails,
    stop_routes_the_option_only_to_observations_after_a_real_term_or_kill_attempt,
    stop_withholds_the_option_from_a_post_term_observation_that_sent_no_term,
    stop_routes_the_option_to_a_post_kill_question_after_the_kill_attempt,
    stop_counts_a_native_esrch_term_as_an_attempt_for_its_post_observation,
    stop_withholds_the_option_from_an_injected_pre_kill_question,
    stop_carries_the_option_on_an_injected_post_kill_question_after_the_kill,
    stop_budget_defaults_to_twenty_seconds_on_performance_now_and_throws_once_exhausted,
}
