use super::fixture::{assert_no_data_dir_env, marker, marker_in};
use project_fake::open_fake_project;
use server_core::projects::OpenProjects;
use ::tool_protocol::{CliIndexGate, SessionCall, Tool, ToolCall, ToolResult};
use ::server_core_tools::protocol::ToolRegistry;
use ::shared::test_repo::TempDir;
use serde_json::{json, Value};
use server_host_session::engine::Engine;
use server_host_session::protocol::Session;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

/// Answers with the anchor root, the project path and the CLI index root its call carries, and counts its calls.
struct RootProbe {
    calls: Arc<AtomicUsize>,
}

impl Tool for RootProbe {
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
        self.calls.fetch_add(1, Ordering::SeqCst);
        let seen = json!({
            "anchorRoot": call.anchor.root,
            "projectPath": call.project_path,
            "cliIndexRoot": session.cli_index_root,
        });
        Ok(ToolResult::text(seen.to_string()))
    }
}

/// Finds one start uncovered, for the one data folder the call names.
struct UncoveredAt(PathBuf, Option<&'static str>);

impl CliIndexGate for UncoveredAt {
    fn uncovered(&self, tool: &str, start: &Path, _: &Path, folder: Option<&str>, _: &dyn tool_protocol::Projects) -> bool {
        tool == "explore" && start == self.0 && folder == self.1
    }
}

fn session(control: bool, gate: Option<UncoveredAt>) -> (Session, Arc<AtomicUsize>) {
    let calls = Arc::new(AtomicUsize::new(0));
    let mut registry = ToolRegistry::new();
    registry.register(Box::new(RootProbe { calls: calls.clone() }));
    tool_protocol::contracts::tool(registry.get("explore").unwrap());
    if let Some(gate) = gate {
        tool_protocol::contracts::cli_index_gate(&gate, &project_fake::Table::default(), &gate.0, &[
            ("explore", &gate.0, gate.1, true), ("node", &gate.0, gate.1, false),
        ]);
        registry.set_cli_index_gate(Box::new(gate));
    }
    let engine = Engine::new(registry, OpenProjects::new(open_fake_project(), None));
    let session = Session::shared(None, &[], Arc::new(engine)).with_control_client(control);
    (session, calls)
}

fn reply(session: &Session, params: Value) -> Value {
    let request = json!({"jsonrpc": "2.0", "id": 8, "method": "ccting/cliToolCall", "params": params});
    serde_json::from_str(&session.handle_line(&request.to_string()).unwrap()).unwrap()
}

fn git_init(dir: &Path) {
    let status = Command::new("git").args(["init", "-q"]).current_dir(dir).status().unwrap();
    assert!(status.success(), "git init {}", dir.display());
}

fn text_of(reply: &Value) -> String {
    assert!(reply.get("error").is_none(), "{reply}");
    reply["result"]["content"][0]["text"].as_str().unwrap().to_string()
}

fn named(at: &Path) -> Value {
    json!({"code": -32602, "message": format!("Ting not initialized in {}", at.display()),
           "data": {"errorName": "notInitialized"}})
}

#[test]
fn cli_tool_call_admits_a_nested_repository_under_the_index_root_and_refuses_outside_it() {
    assert_no_data_dir_env();
    let outer = TempDir::new("cli-tool-call-outer");
    let beyond = TempDir::new("cli-tool-call-beyond");
    let nested = outer.join("packages/inner");
    std::fs::create_dir_all(&nested).unwrap();
    git_init(&outer.path);
    git_init(&nested);
    marker(&outer.path);
    let root = outer.path.to_str().unwrap();
    let call = |project: &Path| json!({"name": "explore", "arguments": {"projectPath": project}, "start": root});
    let (control, calls) = session(true, None);

    let admitted: Value = serde_json::from_str(&text_of(&reply(&control, call(&nested)))).unwrap();
    assert_eq!(admitted["cliIndexRoot"], json!(root), "{admitted}");
    assert_eq!(calls.load(Ordering::SeqCst), 1);

    let refused = text_of(&reply(&control, call(&beyond.path)));
    let expected = format!(
        "This Ting session answers only for the repository it was launched in, {root}, and its git worktrees"
    );
    assert!(refused.starts_with(&expected), "{refused}");
    assert_eq!(calls.load(Ordering::SeqCst), 1);
}

#[test]
fn cli_tool_call_picks_the_root_in_the_calls_folder() {
    let index = TempDir::new("cli-tool-call-folder");
    marker_in(&index.path, ".custom");
    let sub = index.join("sub");
    std::fs::create_dir_all(&sub).unwrap();
    let call = |folder: Option<&str>| match folder {
        Some(folder) => json!({"name": "explore", "arguments": {}, "start": sub, "folder": folder}),
        None => json!({"name": "explore", "arguments": {}, "start": sub}),
    };
    let (control, calls) = session(true, None);
    let (gated, gated_calls) = session(true, Some(UncoveredAt(index.path.clone(), Some(".custom"))));
    assert_eq!(reply(&control, call(Some(".custom")))["result"]["indexRoot"], json!(index.path));
    assert_eq!(reply(&control, call(None))["error"], named(&sub));
    assert_eq!(reply(&gated, call(Some(".custom")))["error"], named(&index.path));
    assert_eq!((calls.load(Ordering::SeqCst), gated_calls.load(Ordering::SeqCst)), (1, 0));
}
