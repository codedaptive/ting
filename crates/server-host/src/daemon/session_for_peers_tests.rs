// codechi:test rit
use super::{session_for_peers, ClientPeers};
use crate::engine::Engine;
use ::server_core::projects::open_fake_project;
use ::server_core::projects::OpenProjects;
use ::server_core::protocol::Tool;
use ::server_core::protocol::ToolCall;
use ::server_core::protocol::ToolRegistry;
use ::server_core::protocol::ToolResult;
use ::shared::test_repo::init_repo;
use ::shared::test_repo::TempDir;
use serde_json::{json, Value};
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
        Ok(ToolResult::text(
            json!({"focus": call.focus, "root": call.anchor.root}).to_string(),
        ))
    }
}

fn engine() -> Arc<Engine> {
    let mut registry = ToolRegistry::new();
    registry.register(Box::new(Echo));
    Arc::new(Engine::new(
        registry,
        OpenProjects::new(open_fake_project(), None),
    ))
}

fn call(session: &crate::protocol::Session, path: &std::path::Path) -> Value {
    let line = json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": "explore", "arguments": {"projectPath": path}}});
    let reply: Value =
        serde_json::from_str(&session.handle_line(&line.to_string()).unwrap()).unwrap();
    reply["result"].clone()
}

mod integration {
    use super::*;

    #[test]
    fn zit_only_control_peers_can_issue_index_write() {
        let peers = ClientPeers {
            pid: 5,
            host_pid: None,
            launch_dir: None,
            focus: None,
            tools: None,
            session: None,
            tokens_saved: None,
            control: true,
        };
        let line = json!({"jsonrpc":"2.0", "id":1, "method":"ccting/indexWrite", "params":{"op":"bogus", "root":"/r"}}).to_string();
        for (peers, expected) in [
            (Some(&peers), json!({"code":-32602, "message":"Unknown op: bogus"})),
            (Some(&ClientPeers { control: false, ..peers.clone() }), json!({"code":-32600, "message":"ccting/indexWrite is only for the ccting CLI"})),
            (None, json!({"code":-32600, "message":"ccting/indexWrite is only for the ccting CLI"})),
        ] {
            let session = session_for_peers(peers, engine(), None);
            let reply: Value = serde_json::from_str(&session.handle_line(&line).unwrap()).unwrap();
            assert_eq!(reply["error"], expected);
        }
    }

    #[test]
    fn zit_the_hello_gives_the_anchor_the_focus_and_the_told_allowlist() {
        let tmp = TempDir::new("peers-session");
        let repo = init_repo(&tmp.join("repo"));
        let peers = ClientPeers {
            pid: 1,
            host_pid: None,
            launch_dir: Some(repo.join("src")),
            focus: Some(vec!["src/".into()]),
            tools: Some("explore".into()),
            session: None,
            tokens_saved: None,
            control: false,
        };
        let session = session_for_peers(Some(&peers), engine(), Some("node"));
        let answer: Value = serde_json::from_str(
            call(&session, &repo)["content"][0]["text"]
                .as_str()
                .unwrap(),
        )
        .unwrap();
        assert_eq!(answer, json!({"focus": ["src"], "root": repo}));
        let refused = session_for_peers(
            Some(&ClientPeers {
                tools: Some("node".into()),
                ..peers
            }),
            engine(),
            None,
        );
        assert_eq!(
            call(&refused, &repo)["content"][0]["text"],
            json!(
                "Error: Tool explore is not enabled for this session (CCTING_MCP_TOOLS)"
            )
        );
    }

    #[test]
    fn zit_without_a_hello_there_is_no_anchor_and_the_process_allowlist_applies() {
        let session = session_for_peers(None, engine(), Some("node"));
        let text = call(&session, std::path::Path::new("/x"))["content"][0]["text"].clone();
        assert!(
            text.as_str()
                .unwrap()
                .contains("did not report the directory"),
            "{text}"
        );
        let tmp = TempDir::new("peers-untold");
        let repo = init_repo(&tmp.join("repo"));
        let peers = ClientPeers {
            pid: 1,
            host_pid: None,
            launch_dir: Some(repo.clone()),
            focus: None,
            tools: None,
            session: None,
            tokens_saved: None,
            control: false,
        };
        let untold = session_for_peers(Some(&peers), engine(), Some("node"));
        assert_eq!(
            call(&untold, &repo)["content"][0]["text"],
            json!("Error: Tool explore is disabled via CCTING_MCP_TOOLS")
        );
    }
}
