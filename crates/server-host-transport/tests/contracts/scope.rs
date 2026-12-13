use project_fake::open_fake_project;
use ::server_core::projects::OpenProjects;
use ::tool_protocol::Tool;
use ::tool_protocol::ToolCall;
use ::server_core_tools::protocol::ToolRegistry;
use ::tool_protocol::ToolResult;
use ::shared::test_repo::init_repo;
use ::shared::test_repo::TempDir;
use serde_json::{json, Value};
use server_host_session::engine::Engine;
use server_host_transport::daemon::{session_for_peers, ClientPeers};
use std::sync::Arc;

struct Echo;

impl Tool for Echo {
    fn name(&self) -> &str {
        "explore"
    }
    fn definition(&self) -> Value {
        json!({"name": "explore", "inputSchema": {"type": "object", "properties": {"projectPath": {"type": "string"}}}})
    }
    fn call(&self, call: &ToolCall) -> Result<ToolResult, String> {
        Ok(ToolResult::text(json!({"focus": call.focus, "root": call.anchor.root}).to_string()))
    }
}

fn engine() -> Arc<Engine> {
    let mut registry = ToolRegistry::new();
    registry.register(Box::new(Echo));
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
    let peers = ClientPeers { pid: 5, host_pid: None, launch_dir: None, focus: None, tools: None, control: true };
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
        control: false,
    };
    let session = session_for_peers(Some(&peers), engine(), Some("node"));
    let answer: Value =
        serde_json::from_str(call(&session, &repo)["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(answer, json!({"focus": ["src"], "root": repo}));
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
