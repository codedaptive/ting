// codechi:test zit

use std::io::{BufRead, BufReader, Write};

use ::builder_process::stop_stale_builder;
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
    assert!(first_lines.any(|line| line.contains("\"op\":\"ready\"")), "spec 53: first builder did not start");
    let mut second = spawn_builder(&state, None, &[]);
    let second_pid = second.0.id();
    let mut lines = BufReader::new(second.0.stdout.take().unwrap()).lines().map_while(Result::ok);
    assert!(lines.by_ref().any(|line| line.contains("\"op\":\"ready\"")), "spec 53: replacement did not start");
    let first = std::cell::RefCell::new(first);
    assert!(wait_until(|| first.borrow_mut().0.try_wait().unwrap().is_some()), "spec 53: old builder still runs");
    let lock: serde_json::Value = serde_json::from_slice(&std::fs::read(state.join("builder.lock")).unwrap()).unwrap();
    assert_eq!(lock["pid"], second_pid, "spec 53: lock must name replacement");
    writeln!(second.0.stdin.as_mut().unwrap(), "{}", json!({"id": 1, "op": "ensure", "projectPath": repo})).unwrap();
    assert!(lines.any(|line| line.contains("\"id\":1") && line.contains("\"ok\":true")), "spec 53: replacement did not answer");
    assert_ne!(first_pid, second_pid);
}

#[test]
fn zit_stop_stale_builder_returns_the_stopped_pid_or_none() {
    let tree = temp_tree("stop-stale-builder");
    let state = tree.root.join("state");
    assert_eq!(stop_stale_builder(&state), Ok(None), "spec 53: no builder");
    let mut first = spawn_builder(&state, None, &[]);
    let pid = first.0.id();
    let mut lines = BufReader::new(first.0.stdout.take().unwrap()).lines().map_while(Result::ok);
    assert!(lines.any(|line| line.contains("\"op\":\"ready\"")), "spec 53: first builder did not start");
    assert_eq!(stop_stale_builder(&state), Ok(Some(pid)), "spec 53: stopped builder pid");
    let first = std::cell::RefCell::new(first);
    assert!(wait_until(|| first.borrow_mut().0.try_wait().unwrap().is_some()), "spec 53: old builder still runs");
    assert_eq!(stop_stale_builder(&state), Ok(None), "spec 53: no builder remains");
}
