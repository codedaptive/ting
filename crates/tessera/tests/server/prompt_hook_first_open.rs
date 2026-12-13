//! Prompt-hook answers through the server before and after it holds a project.

#![cfg(unix)]

use std::io::{BufRead, BufReader, Write};
use std::os::unix::fs::{symlink, PermissionsExt};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use ::index::{build_project_index, IndexOptions};
use ::repo_state::GitVcs;
use ::server_core::projects::OpenProjects;
use ::server_host::builder::{BuilderOnDemand, ProjectBuilder};
use ::server_host::daemon::{Daemon, ServerPaths};
use ::server_host::engine::Engine;
use serde_json::{json, Value};

use super::fixture::{git, init_repo, TempDir};
use super::index_state_masked::masked;

/// The answer on a project the server has not opened equals the answer once it holds the project, with each
/// answer's `Index:` state line masked: the job the first open queues may raise the write count between the calls.
#[test]
fn zit_a_prompt_hook_on_a_project_the_server_has_not_opened_answers_as_once_it_is_held() {
    let temp = TempDir::new("hook");
    let repo = init_repo(&temp.path.join("repo"));
    std::fs::remove_file(repo.join("src/app/main.ts")).unwrap();
    std::fs::write(repo.join("orders.ts"), "\nexport class OrderStateMachine {\n  submitOrder() { return this.transition('submitted'); }\n  transition(state: string) { return state.length > 0; }\n}\n").unwrap();
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-q", "-m", "orders"]);
    // Built with git state, as the builder builds, so the sync a first open queues finds no file to write.
    let vcs = GitVcs::default();
    let built = build_project_index(
        &repo,
        &::store::location::database_path(&repo),
        &IndexOptions { git: Some(&vcs), threads: 1, ..Default::default() },
        Duration::ZERO,
        &mut |_| {},
        None,
    ).unwrap();
    assert!(built.success, "{built:?}");

    let state = temp.path.join("state");
    std::fs::create_dir_all(&state).unwrap();
    let launcher = temp.path.join("builder-launcher");
    symlink(Path::new(env!("CARGO_BIN_EXE_ccting")), temp.path.join("ccting-real")).unwrap();
    std::fs::write(&launcher, "#!/bin/sh\nexport CCTING_NO_WATCH=1\nexec \"$(dirname \"$0\")/ccting-real\" \"$@\"\n").unwrap();
    std::fs::set_permissions(&launcher, std::fs::Permissions::from_mode(0o755)).unwrap();
    let builder = Arc::new(BuilderOnDemand::new(&launcher, &state));
    let releaser = builder.clone();
    let projects = OpenProjects::new(Arc::new(::tool_support::project::open_indexed_project), None)
        .with_release_hook_in(Arc::new(move |root: &Path, _folder: Option<&str>| releaser.release(root)));
    let engine = Engine::new(::cli::registry::tool_registry(), projects).with_builder(builder.clone());
    let daemon = Daemon::start(&ServerPaths::for_state_dir(&::server_host::daemon::TING, &state).unwrap(), engine, "test", None).unwrap();
    let mut writer = UnixStream::connect(&daemon.socket_path).unwrap();
    writer.set_read_timeout(Some(Duration::from_secs(60))).unwrap();
    let mut reader = BufReader::new(writer.try_clone().unwrap());
    let mut hello = String::new();
    reader.read_line(&mut hello).unwrap();
    writeln!(writer, "{}", json!({"ccting_client": 1, "pid": std::process::id(), "control": 1})).unwrap();

    let prompt = "how does submitOrder reach transition?";
    let payload = json!({
        "session_id": "0f1e2d3c-4b5a-6978-8796-a5b4c3d2e1f0",
        "transcript_path": repo.join("transcript.jsonl"),
        "cwd": repo,
        "permission_mode": "default",
        "hook_event_name": "UserPromptSubmit",
        "prompt": prompt,
    }).to_string();
    let params = json!({
        "command": "prompt-hook", "args": [], "launchDir": repo, "start": repo,
        "glyphs": {"unicode": false, "colors": false, "clackUnicode": false}, "stdin": payload,
    });
    let mut replies = Vec::new();
    for id in 1..=2 {
        writeln!(writer, "{}", json!({
            "jsonrpc": "2.0", "id": id, "method": "ccting/cliCommand", "params": params,
        })).unwrap();
        let mut line = String::new();
        reader.read_line(&mut line).unwrap();
        let reply: Value = serde_json::from_str(&line).unwrap();
        assert_eq!(reply["id"], id, "{reply}");
        assert_eq!(reply["result"]["exitCode"], 0, "{reply}");
        replies.push(reply);
    }
    let first = replies[0]["result"]["stdout"].as_str().unwrap();
    let second = replies[1]["result"]["stdout"].as_str().unwrap();
    assert_eq!(masked(first), masked(second));
    assert!(masked(first).contains("\nIndex: [state]"), "{first}");
    assert!(first.contains("Structural context from Ting"), "{first}");
    assert!(first.contains("**Exploration: how does submitOrder reach transition?**"), "{first}");

    drop(writer);
    drop(reader);
    daemon.stop();
    builder.stop();
}
