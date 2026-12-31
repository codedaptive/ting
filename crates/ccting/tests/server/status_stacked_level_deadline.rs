// codechi:test zit
use crate::cli_server::Server;
use crate::own_layer_published::{layered, publish};
use crate::process_slot::process_slot;
use ::builder::BuilderRequest;
use ::shared::test_repo::{git, TempDir};
use serde_json::Value;

const OUTCOME_BOUND_MS: &str = "60000";

#[test]
fn zit_status_on_the_fifth_level_of_a_stack_reads_every_part() {
    let _slot = process_slot(false);
    let stack = TempDir::new("status-three-levels");
    let state = TempDir::new("status-three-levels-state");
    layered(&stack.path, Some(&state.path));
    for (branch, parent) in [("b2", "b1"), ("b3", "b2"), ("b4", "b3")] {
        git(&stack.path, &["checkout", "-q", "-b", branch]);
        git(&stack.path, &["config", &format!("branch.{branch}.ccvcslibparent"), parent]);
        std::fs::write(stack.path.join(format!("{branch}.rs")), format!("pub fn {branch}() {{}}\n")).unwrap();
        git(&stack.path, &["add", "."]);
        git(&stack.path, &["commit", "-q", "-m", branch]);
    }
    publish(&state.path, BuilderRequest::Index {
        id: 2, root: stack.path.to_str().unwrap().into(), folder: None, quiet: true,
    });

    let server = Server::new(state.path.clone());
    let output = server.command(&stack.path)
        .env_remove("CCTING_DIR")
        .env("CCTING_STATUS_DEADLINE_MS", OUTCOME_BOUND_MS)
        .env("CCTING_NO_WATCH", "1")
        .args(["status", "-j"])
        .output().unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    let parsed = serde_json::from_str::<Value>(&stdout);
    let mut failures = Vec::new();
    if output.status.code() != Some(0) {
        failures.push(format!("exit code: {:?}", output.status.code()));
    }
    match parsed {
        Ok(answer) if answer.is_object() => {
            if !answer.get("notReadInTime").is_none_or(|part| part.as_array().is_some_and(|a| a.is_empty())) {
                failures.push("notReadInTime is not absent or empty".to_string());
            }
            if answer["index"]["state"] != "complete" {
                failures.push("index.state is not complete".to_string());
            }
            if !answer["indexState"].as_array().is_some_and(|layers| {
                layers.len() == 5 && layers[0].get("generation").is_some()
                    && layers[1..].iter().zip(["b3", "b2", "b1", "main"])
                        .all(|(layer, branch)| layer.get("graph").is_some() && layer["folder"] == branch)
            }) {
                failures.push("indexState is not an own layer followed by four graphs".to_string());
            }
        }
        _ => failures.push("stdout is not a JSON object".to_string()),
    }
    assert!(failures.is_empty(), "{}\nstdout: {stdout}\nstderr: {}", failures.join("\n"), String::from_utf8_lossy(&output.stderr));
}

#[test]
fn zit_status_on_an_unbuilt_fifth_level_reads_its_lineage() {
    let _slot = process_slot(false);
    let stack = TempDir::new("status-unbuilt-fifth-level");
    let state = TempDir::new("status-unbuilt-fifth-level-state");
    layered(&stack.path, Some(&state.path));
    for (branch, parent) in [("b2", "b1"), ("b3", "b2"), ("b4", "b3")] {
        git(&stack.path, &["checkout", "-q", "-b", branch]);
        git(&stack.path, &["config", &format!("branch.{branch}.ccvcslibparent"), parent]);
        std::fs::write(stack.path.join(format!("{branch}.rs")), format!("pub fn {branch}() {{}}\n")).unwrap();
        git(&stack.path, &["add", "."]);
        git(&stack.path, &["commit", "-q", "-m", branch]);
    }
    let output = Server::new(state.path.clone()).command(&stack.path)
        .env_remove("CCTING_DIR")
        .env("CCTING_STATUS_DEADLINE_MS", OUTCOME_BOUND_MS)
        .env("CCTING_NO_WATCH", "1")
        .args(["status", "-j"])
        .output().unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert_eq!(output.status.code(), Some(0), "{stdout}\n{}", String::from_utf8_lossy(&output.stderr));
    let answer: Value = serde_json::from_str(&stdout).unwrap();
    assert!(answer.get("notReadInTime").is_none_or(|part| part.as_array().is_some_and(|a| a.is_empty())), "{answer}");
    let branches: Vec<_> = answer["lineage"].as_array().unwrap().iter()
        .map(|layer| layer["branch"].as_str().unwrap()).collect();
    assert_eq!(branches, ["main", "b1", "b2", "b3"], "{answer}");
}

#[test]
fn zit_status_on_a_busy_layer_registry_reports_unread_parts() {
    let _slot = process_slot(false);
    let stack = TempDir::new("status-busy-layer-registry");
    let server = Server::outside_root();
    layered(&stack.path, Some(&server.state));
    let started = server.command(&server.state)
        .env_remove("CCTING_DIR")
        .env("CCTING_NO_WATCH", "1")
        .args(["status", "-j"])
        .output().unwrap();
    assert_eq!(started.status.code(), Some(0), "{}", String::from_utf8_lossy(&started.stderr));
    let connection = rusqlite::Connection::open(server.state.join("ccting-graphs.db")).unwrap();
    connection.execute_batch("PRAGMA journal_mode=DELETE; BEGIN EXCLUSIVE").unwrap();
    let output = server.command(&stack.path)
        .env_remove("CCTING_DIR")
        .env("CCTING_STATUS_DEADLINE_MS", "3000")
        .env("CCTING_NO_WATCH", "1")
        .args(["status", "-j"])
        .output().unwrap();
    drop(connection);
    assert_eq!(output.status.code(), Some(0), "{}", String::from_utf8_lossy(&output.stderr));
    let answer: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert!(answer.is_object(), "{answer}");
    let unread = answer["notReadInTime"].as_array().expect("notReadInTime must be an array");
    assert!(unread.iter().any(|part| part == "fileCount"), "{answer}");
    assert_ne!(answer["layerBuild"]["state"], "built", "{answer}");
    assert!(unread.iter().any(|part| part == "layerBuild"), "{answer}");
    assert!(!unread.iter().any(|part| part == "indexState"), "{answer}");
}

#[test]
fn zit_status_during_a_pin_move_reads_every_part() {
    let _slot = process_slot(false);
    let stack = TempDir::new("status-pin-move");
    let state = TempDir::new("status-pin-move-state");
    layered(&stack.path, Some(&state.path));
    git(&stack.path, &["checkout", "-q", "-b", "b2"]);
    git(&stack.path, &["config", "branch.b2.ccvcslibparent", "b1"]);
    std::fs::write(stack.path.join("leaf.rs"), "pub fn leaf_only() {}\n").unwrap();
    git(&stack.path, &["add", "leaf.rs"]);
    git(&stack.path, &["commit", "-q", "-m", "leaf"]);
    publish(&state.path, BuilderRequest::Index {
        id: 2, root: stack.path.to_str().unwrap().into(), folder: None, quiet: true,
    });
    git(&stack.path, &["checkout", "-q", "b1"]);
    std::fs::write(stack.path.join("parent_new.rs"), "pub fn parent_new() {}\n").unwrap();
    git(&stack.path, &["add", "parent_new.rs"]);
    git(&stack.path, &["commit", "-q", "-m", "parent moves"]);
    git(&stack.path, &["checkout", "-q", "b2"]);
    git(&stack.path, &["merge", "-q", "--no-ff", "b1", "-m", "merge parent"]);

    let server = Server::new(state.path.clone());
    let prime = server.command(&stack.path)
        .env_remove("CCTING_DIR")
        .env_remove("CCTING_STATUS_DEADLINE_MS")
        .env("CCTING_NO_WATCH", "1")
        .env("CCTING_FRESH_TIMEOUT_MS", "0")
        .args(["callers", "base", "--json"])
        .output().unwrap();
    let output = server.command(&stack.path)
        .env_remove("CCTING_DIR")
        .env("CCTING_STATUS_DEADLINE_MS", OUTCOME_BOUND_MS)
        .env("CCTING_NO_WATCH", "1")
        .args(["status", "-j"])
        .output().unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut failures = Vec::new();
    if output.status.code() != Some(0) {
        failures.push(format!("exit code: {:?}", output.status.code()));
    }
    match serde_json::from_str::<Value>(&stdout) {
        Ok(answer) if answer.is_object() => {
            if !answer.get("notReadInTime").is_none_or(|part| part.as_array().is_some_and(|a| a.is_empty())) {
                failures.push("notReadInTime is not absent or empty".to_string());
            }
            if answer.get("index").and_then(|index| index.get("state")).is_none() {
                failures.push("index.state is absent".to_string());
            }
            if let Some(build) = answer.get("layerBuild") {
                match build.get("state").and_then(Value::as_str) {
                    Some("queued" | "running" | "built") => {}
                    _ => failures.push("unexpected layerBuild.state".to_string()),
                }
            }
        }
        _ => failures.push("stdout is not a JSON object".to_string()),
    }
    assert!(failures.is_empty(), "{}\nstdout: {stdout}\nstderr: {}\nprime exit: {:?}\nprime stdout: {}\nprime stderr: {}", failures.join("\n"), String::from_utf8_lossy(&output.stderr), prime.status.code(), String::from_utf8_lossy(&prime.stdout), String::from_utf8_lossy(&prime.stderr));
}

#[test]
fn zit_status_on_a_flat_index_reads_every_part() {
    let _slot = process_slot(false);
    let repo = TempDir::new("status-flat-index");
    git(&repo.path, &["init", "-q", "-b", "main"]);
    std::fs::write(repo.path.join("alpha.rs"), "pub fn alpha() {}\n").unwrap();
    std::fs::write(repo.path.join("beta.rs"), "pub fn beta() {}\n").unwrap();
    git(&repo.path, &["add", "."]);
    git(&repo.path, &["commit", "-q", "-m", "main"]);

    let server = Server::outside_root();
    let init = server.command(&repo.path)
        .env("CCTING_NO_WATCH", "1")
        .env_remove("CCTING_DIR")
        .args(["init"])
        .output().unwrap();
    assert_eq!(init.status.code(), Some(0), "init stdout: {}\nstderr: {}", String::from_utf8_lossy(&init.stdout), String::from_utf8_lossy(&init.stderr));
    let before = crate::catch_up_ends::catch_up_ends(&server.state, &repo.path).len();
    let prime = server.command(&repo.path)
        .env("CCTING_NO_WATCH", "1")
        .env_remove("CCTING_DIR")
        .args(["explore", "alpha"])
        .output().unwrap();
    assert_eq!(prime.status.code(), Some(0), "explore stdout: {}\nstderr: {}", String::from_utf8_lossy(&prime.stdout), String::from_utf8_lossy(&prime.stderr));
    crate::wait_for_catch_up::wait_for_catch_up(&server.state, &repo.path, before);

    let output = server.command(&repo.path)
        .env_remove("CCTING_DIR")
        .env("CCTING_STATUS_DEADLINE_MS", OUTCOME_BOUND_MS)
        .env("CCTING_NO_WATCH", "1")
        .args(["status", "-j"])
        .output().unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    let parsed = serde_json::from_str::<Value>(&stdout);
    let mut failures = Vec::new();
    if output.status.code() != Some(0) {
        failures.push(format!("exit code: {:?}", output.status.code()));
    }
    match parsed {
        Ok(answer) if answer.is_object() => {
            if !answer.get("notReadInTime").is_none_or(|part| part.as_array().is_some_and(|a| a.is_empty())) {
                failures.push("notReadInTime is not absent or empty".to_string());
            }
            if answer["index"]["state"] != "complete" {
                failures.push("index.state is not complete".to_string());
            }
            if !answer["indexState"].as_array().is_some_and(|layers| {
                layers.len() == 1 && layers[0].is_object()
                    && layers[0].get("graph").is_none() && layers[0].get("generation").is_none()
            }) {
                failures.push("indexState is not a single plain index".to_string());
            }
        }
        _ => failures.push("stdout is not a JSON object".to_string()),
    }
    assert!(failures.is_empty(), "{}\nstdout: {stdout}\nstderr: {}", failures.join("\n"), String::from_utf8_lossy(&output.stderr));
}
