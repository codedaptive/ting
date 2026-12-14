//! Ownership and signal decisions are observable without scheduler or process-list races.
use super::stop_model::{rejected, stop, stopped};
use serde_json::json;

#[test]
fn cleanup_fork_stop_slow_ps_ends_server_and_builder() {
    let run = stopped(json!({"cap": 10000, "delay": 3000, "failPid": 101}));
    let reads = run.facts["lookups"].as_array().unwrap();
    assert_eq!(run.facts["elapsed"], 12000);
    assert_eq!(reads.iter().filter(|r| r["pid"] == 101).count(), 4);
    assert_eq!(reads[0]["cap"], 10000);
}

#[test]
fn cleanup_inspection_retries_a_transient_ps_timeout_and_stops_the_owned_server_and_builder() {
    let run = stopped(json!({"timeout": 1}));
    let reads = run.facts["lookups"].as_array().unwrap();
    assert_eq!(reads.len(), 11);
    assert_eq!(reads[0], json!({"pid": 101, "outcome": "timeout", "cap": 2000}));
    assert!(reads[1..].iter().all(|r| r["outcome"] == "success" && r["cap"] == 2000));
    assert!(reads[1..3].iter().all(|r| r["pid"] == 101));
}

#[test]
fn cleanup_inspection_signals_nothing_when_the_identity_changes_between_attempts() {
    let run = rejected(json!({"timeout": 2, "swap": true}));
    let reads = run.facts["lookups"].as_array().unwrap();
    assert_eq!(reads.len(), 3);
    assert_eq!(reads[1]["outcome"], "timeout");
    assert!(run.stderr.contains("kind=generic"));
}

#[test]
fn real_launch_shapes_are_owned_and_ignored_terms_escalate_in_order() {
    stopped(json!({"server": "real", "builder": "real"}));
    let run = stop(json!({"server": "ignore", "builder": "ignore"}), 0,
        json!([[101,"SIGTERM"], [101,"SIGKILL"], [102,"SIGTERM"], [102,"SIGKILL"]]), json!([]));
    assert_eq!(run.facts["elapsed"], 1520);
}

#[test]
fn unrelated_and_foreign_processes_survive_and_stale_pids_are_harmless() {
    stop(json!({"server": "unrelated", "builder": "unrelated"}), 0, json!([]), json!([101,102]));
    stop(json!({"builder": "foreign"}), 0, json!([[101,"SIGTERM"]]), json!([102]));
    stop(json!({"server": "gone", "builder": "gone"}), 0, json!([]), json!([]));
    let run = rejected(json!({"builder": "unknown"}));
    assert!(run.stderr.contains("role=builder phase=initial kind=generic"));
}
