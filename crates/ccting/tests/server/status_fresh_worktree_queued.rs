// codechi:test zit
use crate::cli_server::Server;
use crate::own_layer_published::layered;
use crate::process_slot::process_slot;
use ::shared::test_repo::{git, TempDir};
use serde_json::Value;
use std::path::Path;

#[test]
fn zit_status_on_a_fresh_worktree_with_an_unfinished_own_layer_gives_the_building_note() {
    let _slot = process_slot(false);
    let stack = TempDir::new("status-fresh-worktree");
    let state = TempDir::new("status-fresh-worktree-state");
    let repo = stack.join("repo");
    std::fs::create_dir_all(&repo).unwrap();
    layered(&repo, Some(&state.path));
    let worktree = stack.join("worktree");
    git(&repo, &["worktree", "add", "-q", "-b", "b2", worktree.to_str().unwrap()]);
    git(&repo, &["config", "branch.b2.ccvcslibparent", "b1"]);
    std::fs::write(worktree.join("leaf.rs"), "pub fn leaf() {}\n").unwrap();
    git(&worktree, &["add", "leaf.rs"]);
    git(&worktree, &["commit", "-q", "-m", "leaf"]);

    let server = Server::new(state.path.clone());
    let first = server.command(&worktree)
        .env_remove("CCTING_DIR")
        .env_remove("CCTING_STATUS_DEADLINE_MS")
        .env("CCTING_NO_WATCH", "1")
        .args(["callers", "base", "--json"])
        .output().unwrap();
    assert_eq!(first.status.code(), Some(75), "first call exit: {:?}, stdout: {}, stderr: {}", first.status.code(), String::from_utf8_lossy(&first.stdout), String::from_utf8_lossy(&first.stderr));

    let output = server.command(&worktree)
        .env_remove("CCTING_DIR")
        .env_remove("CCTING_STATUS_DEADLINE_MS")
        .env("CCTING_NO_WATCH", "1")
        .args(["status", "-j"])
        .output().unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    let answer = serde_json::from_str::<Value>(&stdout);
    let good = output.status.code() == Some(75) && answer.as_ref().is_ok_and(|answer| {
        answer.is_object()
            && match answer["indexBuild"].as_str() {
                Some("queued") => answer["queuePlace"].as_u64().is_some(),
                Some("building") => answer.get("queuePlace").is_none(),
                _ => false,
            }
            && answer["root"].as_str().is_some_and(|root| {
                Path::new(root).is_absolute()
                    && std::fs::canonicalize(root).ok() == std::fs::canonicalize(&worktree).ok()
            })
            && answer["message"].as_str().is_some_and(|message| !message.is_empty())
            && answer.get("notReadInTime").is_none()
            && answer.get("initialized").is_none()
    });
    assert!(good, "status exit: {:?}, stdout: {stdout}, stderr: {}", output.status.code(), String::from_utf8_lossy(&output.stderr));
}
