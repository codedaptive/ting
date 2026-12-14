use project_fake::session::Listing;
use serde_json::json;
use shared::test_support::TempDir;
use std::sync::{Arc, Mutex};
use tool_explore_controller::{explore_definition, handle_explore};
use tool_explore_registry::explore_tool::ExploreTool;
use tool_explore_session::ExploreSessionState;
use root_api::RepoAnchor;
use tool_protocol::{SessionCall, Tool, ToolCall};
use tool_support_registry::project_tool::ProjectTool;

fn explore() -> ExploreTool {
    ExploreTool {
        project: ProjectTool {
            name: "explore",
            definition: explore_definition,
            answer: handle_explore,
            worktree_notice: true,
        },
    }
}

fn request(dir: &TempDir, args: serde_json::Value) -> ToolCall {
    let root = dir.path.clone();
    ToolCall {
        project_path: root.clone(),
        anchor: RepoAnchor { launch_dir: root.clone(), root, common_dir: None },
        args: args.as_object().unwrap().clone(),
        projects: Arc::new(project_fake::Table::at(&dir.path)),
        focus: Vec::new(),
    }
}

#[test]
fn registered_explore_exposes_its_schema() {
    let tool = explore();
    tool_protocol::contracts::tool(&tool);
    assert_eq!(tool.name(), "explore");
}

#[test]
fn completed_empty_calls_record_and_release_the_slot_before_returning() {
    let slot = Mutex::new(None);
    let allowlist = Listing(&["node"]);
    let dir = TempDir::new("explore-session");
    let call = request(&dir, json!({"query":"missingWidget"}));
    let session = SessionCall::new(&slot, false, &allowlist).with_cli_index_root(&call.project_path);
    for _ in 0..2 {
        let answer = explore().call_in_session(&call, &session).unwrap();
        assert!(!answer.is_error, "{}", answer.content[0].text);
        assert!(slot.try_lock().is_ok());
    }
    let held = slot.lock().unwrap();
    let state = held.as_ref().unwrap().downcast_ref::<ExploreSessionState>().unwrap();
    let snapshot = state.snapshot();
    assert_eq!(snapshot.len(), 1);
    assert_eq!(snapshot[0].call_count, 2);
    assert!(snapshot[0].calls.iter().all(|c| c.emission.files.is_empty()));
}

#[test]
fn invalid_queries_leave_the_initialized_state_empty_and_unlocked() {
    let slot = Mutex::new(None);
    let allowlist = Listing(&["node"]);
    let dir = TempDir::new("explore-session");
    let call = request(&dir, json!({}));
    let session = SessionCall::new(&slot, false, &allowlist).with_cli_index_root(&call.project_path);
    let answer = explore().call_in_session(&call, &session).unwrap();
    assert!(answer.is_error);
    assert_eq!(answer.content[0].text, "Error: query must be a non-empty string");
    assert_eq!(
        serde_json::to_string(&answer).unwrap(),
        r#"{"content":[{"type":"text","text":"Error: query must be a non-empty string"}],"isError":true}"#
    );
    let held = slot.try_lock().expect("validation releases the lock");
    assert!(held.as_ref().unwrap().downcast_ref::<ExploreSessionState>().unwrap().snapshot().is_empty());
}
