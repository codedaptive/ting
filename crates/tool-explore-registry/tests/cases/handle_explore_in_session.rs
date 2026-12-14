use serde_json::json;
use server_core_allowlist::allowlist::ToolAllowlist;
use tool_protocol::SessionCall;
use tool_protocol::Tool;
use tool_explore_session::ExploreSessionState;
use tool_support_project::test_project::TestProject;
use tool_support_registry::index_root_fixture_tests::{open_table, wire_call};

use std::sync::Mutex;

#[test]
fn completed_empty_calls_record_and_release_the_slot_before_returning() {
    let fixture = TestProject::new("session-empty-answer", &[], true);

    let slot = Mutex::new(None);
    let allowlist = ToolAllowlist::default();
    let session = SessionCall::new(&slot, false, &allowlist);
    for _ in 0..2 {
        let call = wire_call(fixture.root(), fixture.root(), json!({"query":"missingWidget"}), &open_table());
        let answer = crate::explore_tool_call::explore().call_in_session(&call, &session).unwrap();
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
    let fixture = TestProject::new("session-invalid-query", &[], true);
    let slot = Mutex::new(None);
    let allowlist = ToolAllowlist::default();
    let session = SessionCall::new(&slot, false, &allowlist);
    let mut call = wire_call(fixture.root(), fixture.root(), json!({}), &open_table());
    call.projects = std::sync::Arc::new(project_fake::Table::at(fixture.root()));
    let answer = crate::explore_tool_call::explore().call_in_session(&call, &session).unwrap();
    assert!(answer.is_error);
    assert_eq!(answer.content[0].text, "Error: query must be a non-empty string");
    let held = slot.try_lock().expect("validation releases the lock");
    assert!(held.as_ref().unwrap().downcast_ref::<ExploreSessionState>().unwrap().snapshot().is_empty());
}
