// codechi:test zit
use ::builder::{BuilderRequest, BuilderService, BuilderToServer};
use ::builder_process::BuilderProcessOptions;
use ::cli_host::{open_project_over_chain, open_status_over_chain};
use ::shared::test_repo::{git, TempDir};
use ::tool_support::project::with_indexed_project;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

pub(crate) fn layered(root: &Path, publish_in: Option<&Path>) {
    std::fs::write(root.join("base.rs"), "pub fn base() {}\n").unwrap();
    git(root, &["init", "-q", "-b", "main"]);
    git(root, &["config", "ccvcslib.trunk", "main"]);
    git(root, &["add", "."]);
    git(root, &["commit", "-q", "-m", "main"]);
    git(root, &["checkout", "-q", "-b", "b1"]);
    git(root, &["config", "branch.b1.ccvcslibparent", "main"]);
    let Some(state) = publish_in else { return };
    std::fs::write(root.join("child.rs"), "pub fn child() {}\n").unwrap();
    git(root, &["add", "child.rs"]);
    git(root, &["commit", "-q", "-m", "child"]);
    publish(state, BuilderRequest::Init { id: 1, root: root.to_str().unwrap().into(), folder: None });
}

pub(crate) fn publish(state: &Path, request: BuilderRequest) {
    let mut options = BuilderProcessOptions::new(state).service;
    options.home = Some(state.to_path_buf());
    let watch_options = options.watch_options;
    options.watch_options = Arc::new(move || {
        let mut options = watch_options();
        options.watch.probe.env = Some([("CCTING_NO_WATCH".into(), "1".into())].into());
        options
    });
    options.send = Arc::new(|message| {
        if let BuilderToServer::Reply(reply) = message {
            assert!(reply.ok, "{reply:?}");
        }
    });
    let builder = BuilderService::start(options).unwrap();
    builder.handle(request);
    builder.stop(Duration::from_secs(60));
}

#[test]
fn zit_open_status_over_chain_opens_the_published_own_layer() {
    let stack = TempDir::new("status-chain-built");
    let state = TempDir::new("status-chain-built-state");
    layered(&stack.path, Some(&state.path));
    let project = open_status_over_chain(&state.path, &stack.path, None).unwrap();
    assert!(project.db_path.file_name().unwrap().to_str().unwrap().starts_with("ccting-own-"));
}

#[test]
fn zit_open_project_over_chain_opens_the_published_own_layer() {
    let stack = TempDir::new("project-chain-built");
    let state = TempDir::new("project-chain-built-state");
    layered(&stack.path, Some(&state.path));
    let handle = open_project_over_chain(&state.path, &stack.path, None).unwrap();
    with_indexed_project(handle.as_ref(), |project| {
        assert!(project.db_path().file_name().unwrap().to_str().unwrap().starts_with("ccting-own-"));
    }).unwrap();
}

#[test]
fn zit_index_built_in_is_true_for_a_published_own_layer() {
    let stack = TempDir::new("index-built-own-layer");
    let state = TempDir::new("index-built-own-layer-state");
    layered(&stack.path, Some(&state.path));
    assert!(::server_core::anchor::index_built_in(Some(&state.path), &stack.path, None));
}

#[test]
fn zit_open_project_over_chain_reads_the_trunk_from_the_root_graph_and_the_branch_from_the_own_layer() {
    let stack = TempDir::new("project-chain-root-graph");
    let state = TempDir::new("project-chain-root-graph-state");
    layered(&stack.path, Some(&state.path));
    let handle = open_project_over_chain(&state.path, &stack.path, None).unwrap();
    with_indexed_project(handle.as_ref(), |project| {
        assert!(project.has_base());
        for name in ["base", "child"] {
            let hits = project.search_nodes(name, &[], 10).unwrap();
            assert!(hits.iter().any(|hit| hit.node.name == name), "{name}: {:?}",
                hits.iter().map(|hit| &hit.node.name).collect::<Vec<_>>());
        }
    }).unwrap();
}

#[test]
fn zit_open_project_over_three_levels_reads_trunk_and_leaf() {
    let stack = TempDir::new("project-three-levels");
    let state = TempDir::new("project-three-levels-state");
    layered(&stack.path, Some(&state.path));
    git(&stack.path, &["checkout", "-q", "-b", "b2"]);
    git(&stack.path, &["config", "branch.b2.ccvcslibparent", "b1"]);
    std::fs::write(stack.path.join("leaf.rs"), "use crate::base::base;\npub fn leaf_only() { base(); }\n").unwrap();
    git(&stack.path, &["add", "leaf.rs"]);
    git(&stack.path, &["commit", "-q", "-m", "leaf"]);
    publish(&state.path, BuilderRequest::Index {
        id: 2, root: stack.path.to_str().unwrap().into(), folder: None, quiet: true,
    });

    let handle = open_project_over_chain(&state.path, &stack.path, None).unwrap();
    with_indexed_project(handle.as_ref(), |project| {
        assert!(project.has_base());
        for name in ["base", "child", "leaf_only"] {
            let hits = project.search_nodes(name, &[], 10).unwrap();
            assert!(hits.iter().any(|hit| hit.node.name == name), "{name}: {:?}",
                hits.iter().map(|hit| &hit.node.name).collect::<Vec<_>>());
        }
        let result = ::tool_nav::handlers::callers::handle_callers::handle_callers(
            project, serde_json::json!({"symbol": "base", "format": "json"}).as_object().unwrap(), None,
        );
        let answer = &result.content[0].text;
        assert!(!result.is_error, "{answer}");
        let value: serde_json::Value = serde_json::from_str(answer).unwrap();
        assert!(value["callers"].as_array().unwrap().iter().any(|caller|
            caller["name"] == "leaf_only" && caller["filePath"] == "leaf.rs"), "{answer}");
    }).unwrap();
}

#[cfg(unix)]
#[test]
fn zit_tool_call_reads_a_published_own_layer_without_a_root_database() {
    use crate::cli_server::Server;
    use serde_json::{json, Value};
    use std::io::{BufRead, BufReader, Write};
    use std::os::unix::net::UnixStream;

    let stack = TempDir::new("tool-call-own-layer");
    let state = TempDir::new("tool-call-own-layer-state");
    layered(&stack.path, Some(&state.path));
    assert!(!::store::location::database_path(&stack.path).exists());
    assert!(::server_core::anchor::index_built_in(Some(&state.path), &stack.path, None));

    let server = Server::new(state.path.clone());
    let started = server.command(&state.path).env_remove("CCTING_DIR")
        .env("CCTING_NO_WATCH", "1").args(["status", "-j"]).output().unwrap();
    assert!(started.status.success(), "{}", String::from_utf8_lossy(&started.stderr));
    let lock: Value = serde_json::from_slice(&std::fs::read(state.path.join("server.pid")).unwrap()).unwrap();
    let mut writer = UnixStream::connect(lock["socketPath"].as_str().unwrap()).unwrap();
    writer.set_read_timeout(Some(Duration::from_secs(60))).unwrap();
    let mut reader = BufReader::new(writer.try_clone().unwrap());
    let mut line = String::new();
    reader.read_line(&mut line).unwrap();
    writeln!(writer, "{}", json!({"ccting_client": 1, "pid": std::process::id(), "launchDir": stack.path, "focus": [], "tools": ""})).unwrap();
    writeln!(writer, "{}", json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": "explore", "arguments": {"projectPath": stack.path, "query": "child"}}})).unwrap();
    line.clear();
    reader.read_line(&mut line).unwrap();
    let answer: Value = serde_json::from_str(&line).unwrap();
    assert_eq!(answer["id"], 1, "{answer}");
    assert_ne!(answer["result"]["isError"], true, "{answer}");
    let text = answer["result"]["content"][0]["text"].as_str().unwrap();
    assert!(text.contains("pub fn child()"), "{text}");
    assert!(text.contains("child.rs"), "{text}");
    assert!(!::store::location::database_path(&stack.path).exists());
}
