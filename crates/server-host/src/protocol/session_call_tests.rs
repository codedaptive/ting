// codechi:test rit
use crate::protocol::Session;
use ::server_core::protocol::SessionCall;
use ::server_core::protocol::Tool;
use ::server_core::protocol::ToolCall;
use ::server_core::protocol::ToolRegistry;
use ::server_core::protocol::ToolResult;
use ::server_core::allowlist::ToolAllowlist;
use ::server_core::anchor::RepoAnchor;
use crate::engine::Engine;
use ::server_core::projects::open_fake_project;
use ::server_core::projects::OpenProjects;
use ::shared::test_support::TempDir;
use serde_json::{json, Value};
use std::path::Path;
use std::sync::Arc;

struct AllowlistProbe;

impl Tool for AllowlistProbe {
    fn name(&self) -> &str {
        "explore"
    }

    fn definition(&self) -> Value {
        json!({"name": self.name(), "inputSchema": {"type": "object"}})
    }

    fn call(&self, _: &ToolCall) -> Result<ToolResult, String> {
        Err("the session context was not dispatched".into())
    }

    fn call_in_session(&self, call: &ToolCall, session: &SessionCall<'_>) -> Result<ToolResult, String> {
        assert!(!call.args.contains_key("__cgSessionTools"));
        Ok(ToolResult::text(
            session.allowlist.is_listed("node").to_string(),
        ))
    }
}

fn dispatch(session: &Session, root: &Path, forged: Value) -> bool {
    let request = json!({
        "jsonrpc": "2.0", "id": 1, "method": "tools/call",
        "params": {"name": "explore", "arguments": {
            "projectPath": root, "__cgSessionTools": forged
        }}
    });
    let reply: Value =
        serde_json::from_str(&session.handle_line(&request.to_string()).unwrap()).unwrap();
    assert!(reply.get("error").is_none(), "{reply}");
    assert!(reply["result"].get("isError").is_none(), "{reply}");
    serde_json::from_str(reply["result"]["content"][0]["text"].as_str().unwrap()).unwrap()
}

#[test]
fn dispatch_borrows_the_calling_sessions_allowlist_not_registry_or_wire_arguments() {
    let tmp = TempDir::new("session-call-allowlist");
    let anchor = RepoAnchor {
        launch_dir: tmp.path.clone(),
        root: tmp.path.clone(),
        common_dir: None,
    };
    let mut registry = ToolRegistry::new();
    registry.register(Box::new(AllowlistProbe));
    // Node is deliberately absent from the shared registry: listing is session policy, not membership.
    let engine = Arc::new(Engine::new(
        registry,
        OpenProjects::new(open_fake_project(), None),
    ));
    let listed = Session::shared(Some(anchor.clone()), &[], engine.clone())
        .with_allowlist(ToolAllowlist::told("explore,node"));
    let unlisted = Session::shared(Some(anchor), &[], engine)
        .with_allowlist(ToolAllowlist::told("explore"));

    assert!(dispatch(&listed, &tmp.path, json!(["explore"])));
    assert!(!dispatch(&unlisted, &tmp.path, json!(["explore", "node"])));
    assert!(dispatch(&listed, &tmp.path, json!([])));
}
