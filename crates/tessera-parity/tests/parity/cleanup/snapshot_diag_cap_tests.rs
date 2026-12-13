//! Test-clock ps caps across the stop's initial and signal-stage observations.
use crate::cleanup::fork_stop_tests::{adapter, clock, test_clock_stop_args, TEST_PS_CAP_MS};
use crate::cleanup::{is_alive, run_sh, set_var, Reaper};
use crate::test_dir::TestDir;

use super::snapshot_diag_fields::assert_field;
use super::snapshot_diag_fixture::{malformed_row, setup, start_pair, target_stage};
use super::snapshot_diag_trace::traced;

// slow: two deliberately delayed ps calls and fixture teardown.
#[test]
fn snapshot_cap_slow_unmatched_row() {
    let root = TestDir::new("snapshot-cap-unmatched");
    let diag = setup(&root.path);
    let (server, builder) = start_pair(&root.path, &diag, "respond", "respond");
    let _reaped = Reaper { root: root.path.clone() };
    diag.script(&malformed_row(), "", 0);
    diag.delay(3);
    let stop = run_sh(&adapter(), &test_clock_stop_args().each_ref().map(String::as_str), &diag.env);
    assert_eq!(stop.code, 1);
    assert!(is_alive(server) && is_alive(builder));
    assert_eq!(diag.calls(), 2);
    assert_field(&stop.stderr, "kind", "unreadable-row");
    assert_field(&stop.stderr, "row", "unmatched");
    assert_field(&stop.stderr, "attempt", "2/2");
    assert_field(&stop.stderr, "cap_ms", &TEST_PS_CAP_MS.to_string());
}

// slow: the held first call consumes the test cap, then the retry sleeps three seconds.
#[test]
fn snapshot_cap_slow_retry_after_held_first() {
    let root = TestDir::new("snapshot-cap-held");
    let diag = setup(&root.path);
    let (server, builder) = start_pair(&root.path, &diag, "respond", "respond");
    let _reaped = Reaper { root: root.path.clone() };
    diag.script("", "", 0);
    diag.hold(1);
    diag.delay(3);
    let stop = run_sh(&adapter(), &test_clock_stop_args().each_ref().map(String::as_str), &traced(&diag));
    assert_eq!(stop.code, 1);
    assert!(is_alive(server) && is_alive(builder));
    let trace = diag.ps_trace();
    let records: Vec<_> = trace.lines().collect();
    assert_eq!(records.len(), 2, "ps trace:\n{trace}");
    assert_eq!(records[0], format!("invocation=1 kind=timeout cap_ms={TEST_PS_CAP_MS} code=ETIMEDOUT signal=SIGKILL"), "ps trace:\n{trace}");
    assert!(records[1].contains(&format!("invocation=2 kind=success cap_ms={TEST_PS_CAP_MS}")), "ps trace:\n{trace}");
    assert_eq!(diag.calls(), 2);
    assert!(!diag.state.join("server.term").exists());
    assert!(!diag.state.join("builder.term").exists());
    assert_field(&stop.stderr, "kind", "unreadable-row");
    assert_field(&stop.stderr, "output", "empty");
    assert_field(&stop.stderr, "attempt", "2/2");
}

// slow: teardown may wait for the fixture hang guard on a starved host.
fn snapshot_cap_invalid_export_fails_before_lookup() {
    let root = TestDir::new("snapshot-cap-invalid");
    let diag = setup(&root.path);
    let (server, builder) = start_pair(&root.path, &diag, "respond", "respond");
    let _reaped = Reaper { root: root.path.clone() };
    let path = root.path.join("invalid-clock.mjs");
    std::fs::write(&path, "export const now = () => performance.now();\nexport const ps_cap_ms = 0;\n").unwrap();
    let stop = run_sh(&adapter(), &["fork", "stop", "--test-clock", path.to_str().unwrap()], &diag.env);
    assert_eq!(stop.code, 1);
    assert_eq!(diag.calls(), 0, "invalid cap performed a lookup");
    assert_field(&stop.stderr, "kind", "generic");
    assert!(is_alive(server) && is_alive(builder));
}

// slow: reaching the post-TERM observation and fixture teardown takes real time.
fn snapshot_cap_reaches_terminate_observations() {
    let root = TestDir::new("snapshot-cap-post-term");
    let diag = setup(&root.path);
    let (server, builder) = start_pair(&root.path, &diag, "ignore", "respond");
    let _reaped = Reaper { root: root.path.clone() };
    let mark = diag.state.join("server.term");
    let mut env = traced(&diag);
    target_stage(&mut env, server, &mark);
    diag.script("", "", 1);
    let stop = run_sh(&adapter(), &test_clock_stop_args().each_ref().map(String::as_str), &env);
    assert_eq!(stop.code, 1);
    assert!(mark.exists(), "the server was never sent SIGTERM");
    assert!(is_alive(server) && is_alive(builder));
    assert_field(&stop.stderr, "phase", "post-SIGTERM");
    let trace = diag.ps_trace();
    assert!(trace.lines().count() > 4, "no observations beyond initial inspections:\n{trace}");
    for record in trace.lines() {
        assert!(record.contains(&format!(" cap_ms={TEST_PS_CAP_MS} ")), "wrong cap in ps trace:\n{trace}");
    }
}

// slow: both timeout-mode ps calls spend the default two-second cap.
fn snapshot_cap_clock_without_override_keeps_default() {
    let root = TestDir::new("snapshot-cap-default");
    let diag = setup(&root.path);
    let (server, builder) = start_pair(&root.path, &diag, "respond", "respond");
    let _reaped = Reaper { root: root.path.clone() };
    let mut env = diag.env.clone();
    set_var(&mut env, "SNAP_DIAG_MODE", "timeout");
    let path = clock("stall_tolerant_clock.mjs");
    let stop = run_sh(&adapter(), &["fork", "stop", "--test-clock", path.to_str().unwrap()], &env);
    assert_eq!(stop.code, 1);
    assert!(is_alive(server) && is_alive(builder));
    assert_eq!(diag.calls(), 2);
    assert_field(&stop.stderr, "kind", "timeout");
    assert_field(&stop.stderr, "cap_ms", "2000");
    assert_field(&stop.stderr, "attempt", "2/2");
}

case_table! {
    snapshot_cap_invalid_export_fails_before_lookup,
    snapshot_cap_reaches_terminate_observations,
    snapshot_cap_clock_without_override_keeps_default,
}
