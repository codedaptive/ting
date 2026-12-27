// codechi:test zit

use std::io::{BufRead, BufReader, Write};

use ::builder_process::stop_stale_builder;
use ::store::registry::{JobTarget, PreparingGraph, Registry};
use serde_json::json;

use crate::builder_process_support::{spawn_builder, wait_until};
use crate::support::{temp_tree, write};

#[test]
fn zit_new_builder_process_stops_an_old_one_on_its_state_folder() {
    let tree = temp_tree("builder-process-takeover");
    let state = tree.root.join("state");
    let repo = tree.root.join("repo");
    write(&repo, "file.rs", "pub fn fixture() {}\n");
    let mut first = spawn_builder(&state, None, &[]);
    let first_pid = first.0.id();
    let mut first_lines = BufReader::new(first.0.stdout.take().unwrap()).lines().map_while(Result::ok);
    assert!(first_lines.any(|line| line.contains("\"op\":\"ready\"")), "rule 9: first builder did not start");
    let mut second = spawn_builder(&state, None, &[]);
    let second_pid = second.0.id();
    let mut lines = BufReader::new(second.0.stdout.take().unwrap()).lines().map_while(Result::ok);
    assert!(lines.by_ref().any(|line| line.contains("\"op\":\"ready\"")), "rule 9: replacement did not start");
    let first = std::cell::RefCell::new(first);
    assert!(wait_until(|| first.borrow_mut().0.try_wait().unwrap().is_some()), "rule 9: old builder still runs");
    let lock: serde_json::Value = serde_json::from_slice(&std::fs::read(state.join("builder.pid")).unwrap()).unwrap();
    assert_eq!(lock["pid"], second_pid, "rule 9: lock must name replacement");
    writeln!(second.0.stdin.as_mut().unwrap(), "{}", json!({"id": 1, "op": "ensure", "projectPath": repo})).unwrap();
    assert!(lines.any(|line| line.contains("\"id\":1") && line.contains("\"ok\":true")), "rule 9: replacement did not answer");
    assert_ne!(first_pid, second_pid);
}

#[test]
fn zit_hold_left_by_a_killed_builder_is_cleared_at_the_next_takeover() {
    let tree = temp_tree("builder-process-stale-hold");
    let state = tree.root.join("state");
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis().try_into().unwrap();
    let registry = Registry::open_rebuilding(&state, now).unwrap();
    let job_id = registry.queue_job(&JobTarget::Branch {
        repository: "repository".into(), branch: "main".into(), commit: "commit".into(),
    }, &[]).unwrap();
    let (graph_id, _) = registry.prepare_graph(&PreparingGraph {
        repository: "repository".into(), branch: "main".into(), commit: "commit".into(),
        parent: None, scope_digest: "scope".into(),
    }).unwrap();
    registry.hold_graph(job_id, graph_id).unwrap();
    drop(registry);

    let mut builder = spawn_builder(&state, None, &[]);
    let mut lines = BufReader::new(builder.0.stdout.take().unwrap()).lines().map_while(Result::ok);
    assert!(lines.any(|line| line.contains("\"op\":\"ready\"")), "replacement did not start");
    let registry = Registry::open(&state).unwrap();
    assert!(registry.read().unwrap().jobs.is_empty());
    assert!(registry.discard_unpublished_graph(graph_id, None).is_ok());
}

#[test]
fn zit_stop_stale_builder_returns_the_stopped_pid_or_none() {
    let tree = temp_tree("stop-stale-builder");
    let state = tree.root.join("state");
    assert_eq!(stop_stale_builder(&state), Ok(None), "rule 9: no builder");
    let mut first = spawn_builder(&state, None, &[]);
    let pid = first.0.id();
    let mut lines = BufReader::new(first.0.stdout.take().unwrap()).lines().map_while(Result::ok);
    assert!(lines.any(|line| line.contains("\"op\":\"ready\"")), "rule 9: first builder did not start");
    assert_eq!(stop_stale_builder(&state), Ok(Some(pid)), "rule 9: stopped builder pid");
    let first = std::cell::RefCell::new(first);
    assert!(wait_until(|| first.borrow_mut().0.try_wait().unwrap().is_some()), "rule 9: old builder still runs");
    assert_eq!(stop_stale_builder(&state), Ok(None), "rule 9: no builder remains");
}
