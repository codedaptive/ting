//! Failures at each stop stage use the same bounded diagnostics and leave unproved targets alone.
use super::snapshot_diag_fields::*;
use crate::cleanup::stop_model::{rejected, stop, Stop};
use serde_json::json;

fn diagnostic(run: &Stop, role: &str, phase: &str, kind: &str) {
    assert_no_secrets(&run.stderr);
    assert_one_bounded_line(&run.stderr);
    assert_field(&run.stderr, "role", role);
    assert_field(&run.stderr, "phase", phase);
    assert_field(&run.stderr, "kind", kind);
    if kind != "generic" {
        assert_timing(&run.stderr);
    }
}

#[test]
fn cleanup_inspection_fails_and_signals_nothing_when_ps_keeps_timing_out() {
    let run = rejected(json!({"timeout": "always"}));
    diagnostic(&run, "server", "initial", "timeout");
    for (key, expected) in [("code","ETIMEDOUT"), ("signal","SIGKILL"), ("cap_ms","2000"), ("attempt","2/2")] {
        assert_field(&run.stderr, key, expected);
    }
    let reads = run.facts["lookups"].as_array().unwrap();
    assert_eq!(reads.len(), 2);
    assert!(reads.iter().all(|r| r["cap"] == 2000 && r["outcome"] == "timeout"));
}

#[test]
fn snapshot_cap_slow_unmatched_row() {
    let row = format!("{SECRET_HEADER}{}{SECRET_TAIL}\n", "x".repeat(16384));
    let run = rejected(json!({"row": row, "cap": 10000, "delay": 3000}));
    diagnostic(&run, "server", "initial", "unreadable-row");
    assert_eq!(run.facts["elapsed"], 6000);
    assert_eq!(run.facts["lookups"].as_array().unwrap().len(), 2);
    for (key, expected) in [("output","nonempty"), ("lines","1"), ("row","unmatched"), ("attempt","2/2"), ("cap_ms","10000")] {
        assert_field(&run.stderr, key, expected);
    }
}

#[test]
fn snapshot_cap_slow_retry_after_held_first() {
    for held in [false, true] {
        for status in [0, 1] {
            let stderr = format!("{SECRET_STDERR}{}{SECRET_STDERR}", "y".repeat(4096));
            let run = rejected(json!({"cap": 10000, "delay": 3000, "timeout": u8::from(held),
                "row": "", "stderr": stderr, "status": status}));
            let reads = run.facts["lookups"].as_array().unwrap();
            assert_eq!(reads.len(), if held { 2 } else { 1 });
            assert!(reads.iter().all(|r| r["cap"] == 10000));
            if held {
                assert_eq!(reads[0]["outcome"], "timeout");
            }
            assert_field(&run.stderr, "attempt", if held { "2/2" } else { "1/2" });
            if status == 0 {
                diagnostic(&run, "server", "initial", "unreadable-row");
                assert_field(&run.stderr, "output", "empty");
                assert_eq!(reads.last().unwrap()["outcome"], "success");
            } else {
                diagnostic(&run, "server", "initial", "exit");
                assert_eq!(reads.last().unwrap()["outcome"], "exit");
                assert_field(&run.stderr, "status", "1");
                assert_field(&run.stderr, "signal", "none");
                assert!(!run.stderr.contains("Command failed") && !run.stderr.contains("lstart="));
            }
        }
    }
}

#[test]
fn snapshot_cap_invalid_export_fails_before_lookup() {
    let run = rejected(json!({"cap": 0}));
    assert_eq!(run.facts["lookups"], json!([]));
    assert_field(&run.stderr, "kind", "generic");
}

#[test]
fn snapshot_cap_reaches_terminate_observations() {
    let run = stop(json!({"cap": 10000, "server": "ignore", "failPid": 101,
        "afterTerm": true, "status": 1, "stderr": SECRET_STDERR}),
        1, json!([[101,"SIGTERM"]]), json!([101,102]));
    diagnostic(&run, "server", "post-SIGTERM", "exit");
    assert_field(&run.stderr, "status", "1");
    let reads = run.facts["lookups"].as_array().unwrap();
    assert_eq!(reads.len(), 7);
    assert!(reads.iter().all(|r| r["cap"] == 10000));
}

#[test]
fn failed_initial_and_final_builder_checks_withhold_builder_signals() {
    let first = rejected(json!({"failPid": 102, "status": 1, "stderr": SECRET_STDERR}));
    diagnostic(&first, "builder", "initial", "exit");
    let last = stop(json!({"failPid": 102, "afterTerm": true, "status": 1, "stderr": SECRET_STDERR}),
        1, json!([[101,"SIGTERM"]]), json!([102]));
    diagnostic(&last, "final-builder", "initial", "exit");
    for run in [first, last] {
        assert_field(&run.stderr, "status", "1");
    }
}

#[test]
fn unproven_node_identity_hides_command_and_environment() {
    // SAFETY: getuid takes no arguments and cannot fail.
    let uid = unsafe { libc::getuid() };
    let row = format!("Mon Nov 3 10:00:00 2026 {uid} S node {SECRET_TAIL} PARITY_HOME={SECRET_ENV}");
    let run = rejected(json!({"row": row}));
    diagnostic(&run, "server", "initial", "generic");
}

#[test]
fn invalid_roots_records_and_links_fail_before_inspection_without_leaks() {
    for (options, role) in [
        (json!({"stateFile": SECRET_ENV}), None),
        (json!({"pidText": {"server": SECRET_HEADER}}), Some("server")),
        (json!({"pidText": {"builder": SECRET_HEADER}}), Some("builder")),
        (json!({"linkedPid": true}), Some("builder")),
    ] {
        let run = rejected(options);
        assert_eq!(run.facts["lookups"], json!([]));
        assert_no_secrets(&run.stderr);
        assert_one_bounded_line(&run.stderr);
        assert_field(&run.stderr, "kind", "generic");
        if let Some(role) = role {
            assert_field(&run.stderr, "role", role);
        }
    }
}
