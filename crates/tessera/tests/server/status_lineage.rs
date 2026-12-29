// codechi:test zit
use crate::cli_server::Server;
use crate::fixture::{git, TempDir};
use crate::own_layer_published::{layered, publish};
use crate::process_slot::process_slot;
use ::builder::BuilderRequest;
use ::store::registry::{PreparingGraph, Registry, StoreState};
use serde_json::{json, Value};
use std::path::Path;

fn status(server: &Server, root: &Path, json: bool) -> String {
    let mut command = server.command(root);
    command.env_remove("CCTING_DIR").env("CCTING_STATUS_DEADLINE_MS", "60000")
        .env("CCTING_NO_WATCH", "1").arg("status");
    if json { command.arg("-j"); }
    let output = command.output().unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    String::from_utf8(output.stdout).unwrap()
}

fn head(root: &Path) -> String {
    let output = std::process::Command::new("git").current_dir(root)
        .env_remove("GIT_DIR").env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE").env_remove("GIT_COMMON_DIR")
        .args(["rev-parse", "HEAD"]).output().unwrap();
    assert!(output.status.success());
    String::from_utf8(output.stdout).unwrap().trim().to_owned()
}

#[test]
fn zit_status_lineage_published_branch_move_keeps_old_pin() {
    let _slot = process_slot(false);
    let stack = TempDir::new("lineage-move");
    let state = TempDir::new("lineage-move-state");
    let worktrees = TempDir::new("lineage-move-worktrees");
    layered(&stack.path, Some(&state.path));
    let registry = Registry::open(&state.path).unwrap();
    let before = registry.read().unwrap();
    let old = before.graphs.iter().find(|g| g.branches.iter().any(|b| b == "main") && g.state == StoreState::Published).unwrap();
    let main = worktrees.path.join("main");
    git(&stack.path, &["worktree", "add", "-q", main.to_str().unwrap(), "main"]);
    std::fs::write(main.join("moved.rs"), "pub fn moved() {}\n").unwrap();
    git(&main, &["add", "moved.rs"]);
    git(&main, &["commit", "-q", "-m", "main moves"]);
    let commit = head(&main);
    let sibling = worktrees.path.join("sibling");
    git(&stack.path, &["worktree", "add", "-q", "-b", "sibling", sibling.to_str().unwrap(), "main"]);
    git(&sibling, &["config", "branch.sibling.ccvcslibparent", "main"]);
    std::fs::write(sibling.join("sibling.rs"), "pub fn sibling() {}\n").unwrap();
    git(&sibling, &["add", "sibling.rs"]);
    git(&sibling, &["commit", "-q", "-m", "sibling"]);
    publish(&state.path, BuilderRequest::Init { id: 2, root: sibling.to_str().unwrap().into(), folder: None });
    let after = registry.read().unwrap();
    let newest = after.graphs.iter().find(|g| g.commit == commit && g.state == StoreState::Published).unwrap();
    assert_ne!(newest.graph_id, old.graph_id);
    let server = Server::new(state.path.clone());
    let jobs = registry.read().unwrap().jobs;
    let answer: Value = serde_json::from_str(&status(&server, &stack.path, true)).unwrap();
    if let Some(unread) = answer.get("notReadInTime") {
        let unread = unread.as_array().unwrap();
        for part in ["lineage", "builtWithVersion", "builtWithExtractionVersion", "state", "layerBuild", "indexSync"] {
            assert!(!unread.iter().any(|value| value == part), "{part}: {answer}");
        }
    }
    assert_eq!(answer["lineage"], json!([{
        "branch": "main", "parent": old.parent, "scopeDigest": old.scope_digest,
        "newest": {"id": newest.identity, "commit": commit, "state": "published"},
        "inProgress": null,
        "pinned": {"id": old.identity, "commit": old.commit, "state": "published"}
    }]));
    let line = format!("Graph main: newest {} at {} published; pinned {} at {}", newest.identity.as_deref().unwrap(), &commit[..7], old.identity.as_deref().unwrap(), &old.commit[..7]);
    assert!(status(&server, &stack.path, false).lines().any(|s| s == line));
    assert_eq!(registry.read().unwrap().jobs, jobs);

    #[cfg(unix)]
    {
        use std::io::{BufRead, BufReader, Write};
        use std::os::unix::net::UnixStream;
        use std::time::Duration;

        let lock: Value = serde_json::from_slice(&std::fs::read(state.path.join("server.pid")).unwrap()).unwrap();
        let mut writer = UnixStream::connect(lock["socketPath"].as_str().unwrap()).unwrap();
        writer.set_read_timeout(Some(Duration::from_secs(60))).unwrap();
        let mut reader = BufReader::new(writer.try_clone().unwrap());
        let mut response = String::new();
        reader.read_line(&mut response).unwrap();
        writeln!(writer, "{}", json!({"ccting_client": 1, "pid": std::process::id(), "launchDir": stack.path, "focus": [], "tools": ""})).unwrap();
        writeln!(writer, "{}", json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": "status", "arguments": {"projectPath": stack.path}}})).unwrap();
        response.clear();
        reader.read_line(&mut response).unwrap();
        let answer: Value = serde_json::from_str(&response).unwrap();
        assert_eq!(answer["id"], 1, "{answer}");
        assert_ne!(answer["result"]["isError"], true, "{answer}");
        let text = answer["result"]["content"][0]["text"].as_str().unwrap();
        assert!(text.lines().any(|s| s == line), "{text}");
        assert_eq!(registry.read().unwrap().jobs, jobs);
    }
}

#[test]
fn zit_status_lineage_lists_levels_above_an_unpinned_parent() {
    let _slot = process_slot(false);
    let stack = TempDir::new("lineage-unpinned-parent");
    let state = TempDir::new("lineage-unpinned-parent-state");
    layered(&stack.path, Some(&state.path));
    let registry = Registry::open(&state.path).unwrap();
    let before = registry.read().unwrap();
    let main = before.graphs.iter().find(|g| g.branches.iter().any(|b| b == "main") && g.state == StoreState::Published).unwrap();
    git(&stack.path, &["checkout", "-q", "-b", "b2"]);
    git(&stack.path, &["config", "branch.b2.ccvcslibparent", "b1"]);
    std::fs::write(stack.path.join("leaf.rs"), "pub fn leaf() {}\n").unwrap();
    git(&stack.path, &["add", "leaf.rs"]);
    git(&stack.path, &["commit", "-q", "-m", "leaf"]);
    git(&stack.path, &["checkout", "-q", "-b", "b3"]);
    git(&stack.path, &["config", "branch.b3.ccvcslibparent", "b2"]);
    std::fs::write(stack.path.join("own.rs"), "pub fn own() {}\n").unwrap();
    git(&stack.path, &["add", "own.rs"]);
    git(&stack.path, &["commit", "-q", "-m", "own"]);
    let server = Server::new(state.path.clone());
    let answer: Value = serde_json::from_str(&status(&server, &stack.path, true)).unwrap();
    assert_eq!(answer["lineage"], json!([
        {
            "branch": "main", "parent": null, "scopeDigest": main.scope_digest,
            "newest": {"id": main.identity, "commit": main.commit, "state": "published"},
            "inProgress": null,
            "pinned": {"id": main.identity, "commit": main.commit, "state": "published"}
        },
        {
            "branch": "b1", "parent": main.identity, "scopeDigest": main.scope_digest,
            "newest": null, "inProgress": null, "pinned": null
        },
        {
            "branch": "b2", "parent": null, "scopeDigest": main.scope_digest,
            "newest": null, "inProgress": null, "pinned": null
        }
    ]));
}

#[test]
fn zit_status_lineage_preparing_graph_beside_pin() {
    let _slot = process_slot(false);
    let stack = TempDir::new("lineage-preparing");
    let state = TempDir::new("lineage-preparing-state");
    layered(&stack.path, Some(&state.path));
    let registry = Registry::open(&state.path).unwrap();
    let before = registry.read().unwrap();
    let old = before.graphs.iter().find(|g| g.branches.iter().any(|b| b == "main") && g.state == StoreState::Published).unwrap();
    let commit = "1234567890123456789012345678901234567890";
    let _ = registry.prepare_graph(&PreparingGraph {
        repository: old.repository.clone(), branch: "main".into(), commit: commit.into(),
        parent: old.parent.clone(), scope_digest: old.scope_digest.clone(),
    }).unwrap();
    let server = Server::new(state.path.clone());
    let answer: Value = serde_json::from_str(&status(&server, &stack.path, true)).unwrap();
    assert_eq!(answer["lineage"], json!([{
        "branch": "main", "parent": old.parent, "scopeDigest": old.scope_digest,
        "newest": {"id": old.identity, "commit": old.commit, "state": "published"},
        "inProgress": {"id": null, "commit": commit, "state": "preparing"},
        "pinned": {"id": old.identity, "commit": old.commit, "state": "published"}
    }]));
    let line = format!("Graph main: newest {} at {} published; in progress none at 1234567 preparing; pinned {} at {}", old.identity.as_deref().unwrap(), &old.commit[..7], old.identity.as_deref().unwrap(), &old.commit[..7]);
    assert!(status(&server, &stack.path, false).lines().any(|s| s == line));
}

#[test]
fn zit_status_lineage_without_registry() {
    let _slot = process_slot(false);
    let stack = TempDir::new("lineage-flat");
    let state = TempDir::new("lineage-flat-state");
    git(&stack.path, &["init", "-q", "-b", "main"]);
    std::fs::write(stack.path.join("base.rs"), "pub fn base() {}\n").unwrap();
    git(&stack.path, &["add", "base.rs"]);
    git(&stack.path, &["commit", "-q", "-m", "base"]);
    let store = ::store::Store::open_writer(&::store::location::database_path(&stack.path)).unwrap();
    store.finish_index_job(&Default::default(), &[("fixture", "value")], 1).unwrap();
    store.close().unwrap();
    let server = Server::new(state.path.clone());
    let answer: Value = serde_json::from_str(&status(&server, &stack.path, true)).unwrap();
    assert_eq!(answer.get("lineage"), Some(&Value::Null));
    assert!(status(&server, &stack.path, false).lines().any(|s| s == "**Lineage:** not read (no registry, another format, or busy)"));
}

#[test]
fn zit_status_lineage_reopens_after_own_generation_publish() {
    let _slot = process_slot(false);
    let stack = TempDir::new("lineage-stamp");
    let state = TempDir::new("lineage-stamp-state");
    layered(&stack.path, Some(&state.path));
    let server = Server::new(state.path.clone());
    let before: Value = serde_json::from_str(&status(&server, &stack.path, true)).unwrap();
    assert_eq!(before.get("notReadInTime"), None, "{before}");
    assert_eq!(before["fileCount"], 2, "{before}");
    std::fs::write(stack.path.join("new.rs"), "pub fn new_marker() {}\n").unwrap();
    git(&stack.path, &["add", "new.rs"]);
    git(&stack.path, &["commit", "-q", "-m", "new generation"]);
    publish(&state.path, BuilderRequest::Index { id: 2, root: stack.path.to_str().unwrap().into(), folder: None, quiet: true });
    let after: Value = serde_json::from_str(&status(&server, &stack.path, true)).unwrap();
    assert_eq!(after.get("notReadInTime"), None, "{after}");
    assert_eq!(after["fileCount"], 3, "{after}");
}
