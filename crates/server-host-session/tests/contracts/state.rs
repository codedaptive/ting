use server_core_projects::DiskRoots;
use ::project_roots::resolve_repo_anchor;
use project_fake::open_fake_project;
use ::server_core::projects::OpenProjects;
use ::tool_protocol::SessionCall;
use ::tool_protocol::Tool;
use ::tool_protocol::ToolCall;
use ::server_core_tools::protocol::ToolRegistry;
use ::tool_protocol::ToolResult;
use ::shared::test_repo::init_repo;
use ::shared::test_repo::TempDir;
use serde_json::{json, Value};
use server_host_session::engine::Engine;
use server_host_session::protocol::Session;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

struct StoredState {
    calls: usize,
    drops: Arc<AtomicUsize>,
}

impl Drop for StoredState {
    fn drop(&mut self) {
        self.drops.fetch_add(1, Ordering::SeqCst);
    }
}

struct SessionProbe {
    drops: Arc<AtomicUsize>,
}

impl Tool for SessionProbe {
    fn name(&self) -> &str {
        "explore"
    }

    fn definition(&self) -> Value {
        json!({"name": self.name(), "inputSchema": {"type": "object"}})
    }

    fn call(&self, _: &ToolCall) -> Result<ToolResult, String> {
        Err("the session context was not dispatched".into())
    }

    fn call_in_session(&self, _: &ToolCall, session: &SessionCall<'_>) -> Result<ToolResult, String> {
        let mut slot = session.session_state.lock().unwrap();
        let stored = slot.get_or_insert_with(|| Box::new(StoredState { calls: 0, drops: self.drops.clone() }));
        let state = stored.downcast_mut::<StoredState>().unwrap();
        state.calls += 1;
        Ok(ToolResult::text(json!({"calls": state.calls, "has_builder": session.has_builder}).to_string()))
    }
}

fn probe_engine(drops: Arc<AtomicUsize>) -> Engine {
    let mut registry = ToolRegistry::new();
    registry.register(Box::new(SessionProbe { drops }));
    tool_protocol::contracts::tool(registry.get("explore").unwrap());
    Engine::new(registry, OpenProjects::new(open_fake_project(), None))
}

fn dispatch(session: &Session, repo: &Path) -> Value {
    let request = json!({
        "jsonrpc": "2.0", "id": 1, "method": "tools/call",
        "params": {"name": "explore", "arguments": {
            "projectPath": repo, "has_builder": "forged",
            "_cgExploreSession": {"calls": 999}
        }}
    });
    let reply: Value = serde_json::from_str(&session.handle_line(&request.to_string()).unwrap()).unwrap();
    assert!(reply.get("error").is_none(), "{reply}");
    assert!(reply["result"].get("isError").is_none(), "{reply}");
    serde_json::from_str(reply["result"]["content"][0]["text"].as_str().unwrap()).unwrap()
}

#[test]
fn separate_sessions_on_one_engine_keep_their_state_isolated_across_threads() {
    let tmp = TempDir::new("session-slot-isolation");
    let repo = init_repo(&tmp.join("repo"));
    let drops = Arc::new(AtomicUsize::new(0));
    let engine = Arc::new(probe_engine(drops.clone()));
    let first = Session::shared(Some(resolve_repo_anchor(&DiskRoots, &repo)), &[], engine.clone());
    let second = Session::shared(Some(resolve_repo_anchor(&DiskRoots, &repo)), &[], engine.clone());
    std::thread::scope(|scope| {
        for session in [&first, &second] {
            let repo = &repo;
            scope.spawn(move || {
                for expected in 1..=4 {
                    assert_eq!(dispatch(session, repo)["calls"], json!(expected));
                }
            });
        }
    });
    assert_eq!(drops.load(Ordering::SeqCst), 0);
    drop(first);
    assert_eq!(drops.load(Ordering::SeqCst), 1);
    assert_eq!(dispatch(&second, &repo)["calls"], json!(5));
    drop(second);
    assert_eq!(drops.load(Ordering::SeqCst), 2);
    assert!(engine.registry.get("explore").is_some());
}
