// codechi:test rit
use super::handle_explore_in_session::handle_explore_in_session;
use ::server_core::allowlist::ToolAllowlist;
use ::server_core::protocol::SessionCall;
use crate::explore::session::ExploreSessionState;
use ::tool_support::project::test_project::TestProject;
use serde_json::{json, Map};
use std::cell::RefCell;
use std::sync::Mutex;

#[test]
fn rit_completed_empty_calls_record_and_release_the_slot_before_returning() {
    let fixture = TestProject::new("session-empty-answer", &[], true);
    let project = fixture.open();
    let slot = Mutex::new(None);
    let allowlist = ToolAllowlist::default();
    let session = SessionCall::new(&slot, false, &allowlist);
    for _ in 0..2 {
        let answer = handle_explore_in_session(
            &project,
            json!({"query": "missingWidget"}).as_object().unwrap(),
            None,
            &session,
            false,
            &RefCell::default(),
        );
        assert!(!answer.is_error, "{}", answer.content[0].text);
        assert!(slot.try_lock().is_ok());
    }
    let held = slot.lock().unwrap();
    let state = held
        .as_ref()
        .unwrap()
        .downcast_ref::<ExploreSessionState>()
        .unwrap();
    let snapshot = state.snapshot();
    assert_eq!(snapshot.len(), 1);
    assert_eq!(snapshot[0].call_count, 2);
    assert!(snapshot[0]
        .calls
        .iter()
        .all(|c| c.emission.files.is_empty()));
}

#[test]
fn invalid_queries_leave_the_initialized_state_empty_and_unlocked() {
    let fixture = TestProject::new("session-invalid-query", &[], true);
    let slot = Mutex::new(None);
    let allowlist = ToolAllowlist::default();
    let session = SessionCall::new(&slot, false, &allowlist);
    let answer = handle_explore_in_session(&fixture.open(), &Map::new(), None, &session, true, &RefCell::default());
    assert!(answer.is_error);
    assert_eq!(
        answer.content[0].text,
        "Error: query must be a non-empty string"
    );
    let held = slot.try_lock().expect("validation releases the lock");
    assert!(held
        .as_ref()
        .unwrap()
        .downcast_ref::<ExploreSessionState>()
        .unwrap()
        .snapshot()
        .is_empty());
}
