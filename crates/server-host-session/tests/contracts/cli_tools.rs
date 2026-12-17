use super::fixture::{assert_no_data_dir_env, roots};
use project_fake::open_fake_project;
use server_core_projects::projects::OpenProjects;
use server_tool_fake::{SessionProbe, UncoveredAt};
use ::server_core_tools::protocol::ToolRegistry;
use ::shared::test_support::TempDir;
use serde_json::{json, Value};
use server_host_session::engine::Engine;
use server_host_session::protocol::Session;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

fn session(probe: root_memory::MemoryRoots, gate: Option<UncoveredAt>) -> (Session, Arc<AtomicUsize>) {
    let calls = Arc::new(AtomicUsize::new(0));
    let mut registry = ToolRegistry::new();
    registry.register(Box::new(SessionProbe { calls: calls.clone(), ..Default::default() }));
    tool_protocol::contracts::tool(registry.get("explore").unwrap());
    if let Some(gate) = gate {
        tool_protocol::contracts::cli_index_gate(&gate, &project_fake::Table::default(), &gate.0, &[
            ("explore", &gate.0, gate.1, true), ("node", &gate.0, gate.1, false),
        ]);
        registry.set_cli_index_gate(Box::new(gate));
    }
    let engine = Engine::new(registry, OpenProjects::new(open_fake_project(), None).with_root_probe(Arc::new(probe)));
    let session = Session::shared(None, &[], Arc::new(engine)).with_control_client(true);
    (session, calls)
}

fn reply(session: &Session, params: Value) -> Value {
    let request = json!({"jsonrpc": "2.0", "id": 8, "method": "ccting/cliToolCall", "params": params});
    serde_json::from_str(&session.handle_line(&request.to_string()).unwrap()).unwrap()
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
    let mut probe = roots(&[(&outer.path, None)]);
    for path in [&outer.path, &nested] {
        probe.checkouts.insert(path.clone(), Some(path.join(".git")));
    }
    let root = outer.path.to_str().unwrap();
    let call = |project: &Path| json!({"name": "explore", "arguments": {"projectPath": project}, "start": root});
    let (control, calls) = session(probe, None);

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
    let probe = || roots(&[(&index.path, Some(".custom"))]);
    let sub = index.join("sub");
    std::fs::create_dir_all(&sub).unwrap();
    let call = |folder: Option<&str>| match folder {
        Some(folder) => json!({"name": "explore", "arguments": {}, "start": sub, "folder": folder}),
        None => json!({"name": "explore", "arguments": {}, "start": sub}),
    };
    let (control, calls) = session(probe(), None);
    let (gated, gated_calls) = session(probe(), Some(UncoveredAt(index.path.clone(), Some(".custom"))));
    assert_eq!(reply(&control, call(Some(".custom")))["result"]["indexRoot"], json!(index.path));
    assert_eq!(reply(&control, call(None))["error"], named(&sub));
    assert_eq!(reply(&gated, call(Some(".custom")))["error"], named(&index.path));
    assert_eq!((calls.load(Ordering::SeqCst), gated_calls.load(Ordering::SeqCst)), (1, 0));
}
