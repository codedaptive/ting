// codechi:test zit
use crate::cli_server::Server;
use crate::process_slot::process_slot;
use ::shared::test_repo::{git, TempDir};
use serde_json::Value;

#[test]
fn zit_status_cut_short_names_every_member_it_leaves_out() {
    let _slot = process_slot(false);
    let repo = TempDir::new("status-cut-short");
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
        .env("CCTING_STATUS_DEADLINE_MS", "0")
        .env("CCTING_NO_WATCH", "1")
        .env_remove("CCTING_DIR")
        .args(["status", "-j"])
        .output().unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut failures = Vec::new();
    if output.status.code() != Some(0) {
        failures.push(format!("exit code: {:?}", output.status.code()));
    }
    match serde_json::from_str::<Value>(&stdout) {
        Ok(answer) if answer.is_object() => {
            let unread = answer.get("notReadInTime").and_then(Value::as_array);
            if unread.is_none() {
                failures.push("notReadInTime is not an array".to_string());
            }
            for key in [
                "lastIndexed", "dbSizeBytes", "walSizeBytes", "backend", "journalMode",
                "worktreeMismatch", "rebuildInProgress",
            ] {
                if answer.get(key).is_some() {
                    failures.push(format!("{key} is present"));
                }
                if !unread.is_some_and(|parts| parts.iter().any(|part| part.as_str() == Some(key))) {
                    failures.push(format!("{key} is not listed in notReadInTime"));
                }
            }
            for key in [
                "initialized", "version", "projectPath", "indexPath", "lastIndexed", "fileCount",
                "nodeCount", "edgeCount", "dbSizeBytes", "walSizeBytes", "backend", "journalMode",
                "nodesByKind", "languages", "filesByLanguage", "parsedFilesByLanguage",
                "unparsedLanguages", "pendingChanges", "worktreeMismatch", "rebuildInProgress", "index",
            ] {
                if answer.get(key).is_none()
                    && !unread.is_some_and(|parts| parts.iter().any(|part| part.as_str() == Some(key)))
                {
                    failures.push(format!("{key} is neither present nor listed in notReadInTime"));
                }
            }
        }
        _ => failures.push("stdout is not a JSON object".to_string()),
    }
    assert!(failures.is_empty(), "{}\nstdout: {stdout}\nstderr: {}", failures.join("\n"), String::from_utf8_lossy(&output.stderr));
}
