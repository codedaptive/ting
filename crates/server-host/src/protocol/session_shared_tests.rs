// codechi:test rit
use super::Session;
use ::server_core::protocol::SessionCall;
use ::server_core::protocol::Tool;
use ::server_core::protocol::ToolCall;
use ::server_core::protocol::ToolRegistry;
use ::server_core::protocol::ToolResult;
use ::server_core::allowlist::ToolAllowlist;
use ::server_core::anchor::resolve_repo_anchor;
use crate::builder::test_builder::RecordingBuilder;
use crate::builder::ProjectEnsureOutcome;
use crate::engine::Engine;
use ::server_core::projects::open_fake_project;
use ::server_core::projects::OpenProjects;
use ::shared::test_repo::init_repo;
use ::shared::test_repo::TempDir;
use serde_json::{json, Value};
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

/// Opens the call's project through the server's table and answers its root.
struct OpensProject;

impl Tool for OpensProject {
    fn name(&self) -> &str {
        "explore"
    }
    fn definition(&self) -> Value {
        json!({"name": "explore", "inputSchema": {"type": "object", "properties": {"projectPath": {"type": "string"}}}})
    }
    fn call(&self, call: &ToolCall) -> Result<ToolResult, String> {
        let project = call.projects.open(&call.project_path)?;
        Ok(ToolResult::text(project.root().display().to_string()))
    }
}

#[test]
fn sessions_of_one_engine_share_its_projects_and_keep_their_own_scope() {
    let tmp = TempDir::new("shared");
    let repo = init_repo(&tmp.join("repo"));
    let mut registry = ToolRegistry::new();
    registry.register(Box::new(OpensProject));
    let engine = Arc::new(Engine::new(
        registry,
        OpenProjects::new(open_fake_project(), None),
    ));
    let focus = ["src/".to_string()];
    let first = Session::shared(Some(resolve_repo_anchor(&repo)), &focus, engine.clone());
    let second = Session::shared(Some(resolve_repo_anchor(&repo)), &[], engine.clone())
        .with_allowlist(ToolAllowlist::told("node"));
    assert_eq!(first.focus, ["src"]);
    assert!(second.focus.is_empty());
    let call = json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": "explore", "arguments": {"projectPath": repo}}});
    let answer: Value =
        serde_json::from_str(&first.handle_line(&call.to_string()).unwrap()).unwrap();
    assert_eq!(
        answer["result"]["content"][0]["text"],
        json!(repo.display().to_string())
    );
    assert_eq!(engine.projects.roots(), vec![repo.clone()]);
    let refused: Value =
        serde_json::from_str(&second.handle_line(&call.to_string()).unwrap()).unwrap();
    assert_eq!(refused["result"]["isError"], json!(true));
}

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
        let stored = slot.get_or_insert_with(|| {
            Box::new(StoredState {
                calls: 0,
                drops: self.drops.clone(),
            })
        });
        let state = stored.downcast_mut::<StoredState>().unwrap();
        state.calls += 1;
        Ok(ToolResult::text(
            json!({"calls": state.calls, "has_builder": session.has_builder}).to_string(),
        ))
    }
}

fn probe_engine(drops: Arc<AtomicUsize>) -> Engine {
    let mut registry = ToolRegistry::new();
    registry.register(Box::new(SessionProbe { drops }));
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
    let reply: Value =
        serde_json::from_str(&session.handle_line(&request.to_string()).unwrap()).unwrap();
    assert!(reply.get("error").is_none(), "{reply}");
    assert!(reply["result"].get("isError").is_none(), "{reply}");
    serde_json::from_str(reply["result"]["content"][0]["text"].as_str().unwrap()).unwrap()
}

#[test]
fn separate_sessions_on_one_engine_keep_their_state_isolated_across_threads() {
    let tmp = TempDir::new("session-slot-isolation");
    let repo = init_repo(&tmp.join("repo"));
    let engine = Arc::new(probe_engine(Arc::new(AtomicUsize::new(0))));
    let first = Session::shared(Some(resolve_repo_anchor(&repo)), &[], engine.clone());
    let second = Session::shared(Some(resolve_repo_anchor(&repo)), &[], engine);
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
}

#[test]
fn a_calls_stored_value_survives_into_the_next_call_of_its_session() {
    let tmp = TempDir::new("session-slot-persistence");
    let repo = init_repo(&tmp.join("repo"));
    let engine = Arc::new(probe_engine(Arc::new(AtomicUsize::new(0))));
    let session = Session::shared(Some(resolve_repo_anchor(&repo)), &[], engine);
    assert_eq!(dispatch(&session, &repo)["calls"], json!(1));
    assert_eq!(dispatch(&session, &repo)["calls"], json!(2));
}

#[test]
fn dropping_the_session_drops_its_value_while_the_engine_and_tool_stay_alive() {
    let tmp = TempDir::new("session-slot-drop");
    let repo = init_repo(&tmp.join("repo"));
    let drops = Arc::new(AtomicUsize::new(0));
    let engine = Arc::new(probe_engine(drops.clone()));
    let session = Session::shared(Some(resolve_repo_anchor(&repo)), &[], engine.clone());
    assert_eq!(dispatch(&session, &repo)["calls"], json!(1));
    assert_eq!(drops.load(Ordering::SeqCst), 0);
    drop(session);
    assert_eq!(drops.load(Ordering::SeqCst), 1);
    assert!(engine.registry.get("explore").is_some());
}

#[test]
fn zit_the_session_context_reports_whether_its_engine_has_a_builder() {
    let tmp = TempDir::new("session-builder-context");
    let repo = init_repo(&tmp.join("repo"));
    for has_builder in [false, true] {
        let mut engine = probe_engine(Arc::new(AtomicUsize::new(0)));
        if has_builder {
            let builder = Arc::new(RecordingBuilder::default());
            *builder.outcome.lock().unwrap() = ProjectEnsureOutcome::Ready { root: repo.clone() };
            engine = engine.with_builder(builder);
        }
        let session = Session::shared(Some(resolve_repo_anchor(&repo)), &[], Arc::new(engine));
        assert_eq!(dispatch(&session, &repo)["has_builder"], json!(has_builder));
    }
}

#[test]
fn a_tool_without_a_session_override_is_dispatched_through_its_original_call() {
    let tmp = TempDir::new("session-default-call");
    let repo = init_repo(&tmp.join("repo"));
    let mut registry = ToolRegistry::new();
    registry.register(::server_core::protocol::fake_tool::echo("explore"));
    let session = Session::new(Some(resolve_repo_anchor(&repo)), &[], registry);
    let echoed = dispatch(&session, &repo);
    assert_eq!(echoed, json!({
        "projectPath": repo, "focus": [], "anchorRoot": repo,
        "args": {"projectPath": repo, "has_builder": "forged"}
    }));
}
