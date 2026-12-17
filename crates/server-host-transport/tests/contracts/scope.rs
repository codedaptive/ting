use project_fake::open_fake_project;
use ::server_core_projects::projects::OpenProjects;
use ::server_core_tools::protocol::ToolRegistry;
use ::shared::test_repo::init_repo;
use ::shared::test_support::TempDir;
use serde_json::{json, Value};
use server_host_session::engine::Engine;
use server_host_transport::daemon::session_for_peers;
use server_host_proxy::daemon::ClientPeers;
use std::sync::Arc;

fn engine() -> Arc<Engine> {
    let mut registry = ToolRegistry::new();
    registry.register(server_tool_fake::echo("explore"));
    tool_protocol::contracts::tool(registry.get("explore").unwrap());
    Arc::new(Engine::new(registry, OpenProjects::new(open_fake_project(), None)))
}

fn call(session: &server_host_session::protocol::Session, path: &std::path::Path) -> Value {
    let line = json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": "explore", "arguments": {"projectPath": path}}});
    let reply: Value = serde_json::from_str(&session.handle_line(&line.to_string()).unwrap()).unwrap();
    reply["result"].clone()
}

#[test]
fn only_control_peers_can_issue_index_write() {
    let peers = ClientPeers { pid: 5, host_pid: None, launch_dir: None, focus: None, tools: None, session: None, savings_line: false, control: true };
    let line =
        json!({"jsonrpc":"2.0", "id":1, "method":"ccting/indexWrite", "params":{"op":"bogus", "root":"/r"}})
            .to_string();
    for (peers, expected) in [
        (Some(&peers), json!({"code":-32602, "message":"Unknown op: bogus"})),
        (
            Some(&ClientPeers { control: false, ..peers.clone() }),
            json!({"code":-32600, "message":"ccting/indexWrite is only for the ccting CLI"}),
        ),
        (None, json!({"code":-32600, "message":"ccting/indexWrite is only for the ccting CLI"})),
    ] {
        let session = session_for_peers(peers, engine(), None);
        let reply: Value = serde_json::from_str(&session.handle_line(&line).unwrap()).unwrap();
        assert_eq!(reply["error"], expected);
    }
}

#[test]
fn the_hello_gives_the_anchor_the_focus_and_the_told_allowlist() {
    let tmp = TempDir::new("peers-session");
    let repo = init_repo(&tmp.join("repo"));
    let peers = ClientPeers {
        pid: 1,
        host_pid: None,
        launch_dir: Some(repo.join("src")),
        focus: Some(vec!["src/".into()]),
        tools: Some("explore".into()),
        session: None,
        savings_line: false,
        control: false,
    };
    let session = session_for_peers(Some(&peers), engine(), Some("node"));
    let answer: Value =
        serde_json::from_str(call(&session, &repo)["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(answer["focus"], json!(["src"]));
    assert_eq!(answer["anchorRoot"], json!(repo));
    let inherited = ClientPeers { tools: None, ..peers.clone() };
    let untold = session_for_peers(Some(&inherited), engine(), Some("node"));
    assert_eq!(
        call(&untold, &repo)["content"][0]["text"],
        json!("Error: Tool explore is disabled via CCTING_MCP_TOOLS")
    );
    let missing = session_for_peers(None, engine(), Some("node"));
    let text = call(&missing, &repo)["content"][0]["text"].clone();
    assert!(text.as_str().unwrap().contains("did not report the directory"), "{text}");
}
