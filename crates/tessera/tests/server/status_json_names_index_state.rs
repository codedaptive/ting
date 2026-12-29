// codechi:test zit
use crate::cli_server::Server;
use crate::process_slot::process_slot;
use ::shared::test_repo::{git, TempDir};
use serde_json::Value;

#[test]
fn zit_status_json_names_index_state_when_the_open_is_late() {
    let _slot = process_slot(false);
    let repo = TempDir::new("status-json-index-state");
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

    let mut failures = Vec::new();
    let mut found_late = false;
    let mut last_output = String::new();
    for _ in 0..20 {
        let output = server.command(&repo.path)
            .env("CCTING_STATUS_DEADLINE_MS", "0")
            .env("CCTING_NO_WATCH", "1")
            .env_remove("CCTING_DIR")
            .args(["status", "-j"])
            .output().unwrap();
        let stdout = String::from_utf8_lossy(&output.stdout);
        last_output = format!("stdout: {stdout}\nstderr: {}", String::from_utf8_lossy(&output.stderr));
        let answer = match serde_json::from_str::<Value>(&stdout) {
            Ok(answer) if answer.is_object() => answer,
            _ => {
                failures.push("stdout is not a JSON object".to_string());
                break;
            }
        };
        let unread = answer.get("notReadInTime").and_then(Value::as_array);
        if !unread.is_some_and(|parts| parts.iter().any(|part| part.as_str() == Some("lastIndexed"))) {
            continue;
        }
        found_late = true;
        if output.status.code() != Some(0) {
            failures.push(format!("exit code: {:?}", output.status.code()));
        }
        if answer.get("indexState").is_some() {
            failures.push("indexState is present".to_string());
        }
        if answer.get("index").and_then(|index| index.get("builtWithVersion")) == Some(&Value::Null) {
            for key in ["builtWithVersion", "builtWithExtractionVersion", "state"] {
                if answer["index"].get(key) != Some(&Value::Null) {
                    failures.push(format!("index.{key} is not null"));
                }
            }
        } else if unread.is_some_and(|parts| parts.iter().any(|part| part.as_str() == Some("index"))) {
            failures.push("index is listed in notReadInTime".to_string());
        }
        if !unread.is_some_and(|parts| parts.iter().any(|part| part.as_str() == Some("indexState"))) {
            failures.push("indexState is not listed in notReadInTime".to_string());
        }
        for key in ["builtWithVersion", "builtWithExtractionVersion", "state"] {
            if unread.is_some_and(|parts| parts.iter().any(|part| part.as_str() == Some(key))) {
                failures.push(format!("{key} is listed in notReadInTime"));
            }
        }
    }
    if !found_late {
        failures.push("no answer had a late open in 20 attempts".to_string());
    }
    assert!(failures.is_empty(), "{}\n{last_output}", failures.join("\n"));
}
