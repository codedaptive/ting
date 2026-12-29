// codechi:test rit
use super::handle_explore_in_session::handle_explore_in_session;
use crate::explore::session::{ExploreEmission, ExploreSessionState};
use ::server_core::allowlist::ToolAllowlist;
use ::server_core::protocol::SessionCall;
use ::shared::{Language, NodeKind};
use ::tool_support::project::test_project::{file_record, node, TestProject};
use serde_json::{json, Map};
use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, Once};

#[test]
fn build_releases_the_slot_and_records_on_the_live_state() {
    let fixture = TestProject::with_rows(
        "session-live-record",
        &[node(
            "findWidget",
            NodeKind::Function,
            "widget.rs",
            Language::Rust,
        )],
        &[],
        &[file_record("widget.rs", Language::Rust, 1)],
        true,
    );
    let project = fixture.open();
    let slot = Arc::new(Mutex::new(None));
    let allowlist = ToolAllowlist::default();
    let session = SessionCall::new(&slot, false, &allowlist);
    let unlocked = Arc::new(AtomicBool::new(false));
    let probe_slot = Arc::clone(&slot);
    let probe_unlocked = Arc::clone(&unlocked);
    let first = Once::new();
    let root = fixture.root().to_string_lossy().into_owned();
    project.set_read_probe(Arc::new(move |_store: &::store::Store| {
        first.call_once(|| {
            if let Ok(mut held) = probe_slot.try_lock() {
                probe_unlocked.store(true, Ordering::Relaxed);
                held.get_or_insert_with(|| Box::new(ExploreSessionState::default()))
                    .downcast_mut::<ExploreSessionState>()
                    .unwrap()
                    .record(ExploreEmission {
                        project_root: root.clone(),
                        query: "other".into(),
                        files: vec![],
                        source_bytes: 0,
                        response_bytes: 0,
                    });
            }
        });
    }));
    handle_explore_in_session(
        &project,
        json!({"query": "findWidget"}).as_object().unwrap(),
        None,
        &session,
        false,
        None,
        &RefCell::default(),
    );
    assert!(unlocked.load(Ordering::Relaxed));
    let held = slot.lock().unwrap();
    let state = held
        .as_ref()
        .unwrap()
        .downcast_ref::<ExploreSessionState>()
        .unwrap();
    let snapshot = state.snapshot();
    assert_eq!(snapshot[0].project_root, fixture.root().to_string_lossy());
    assert_eq!(snapshot[0].call_count, 2);
}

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
            None,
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
    let answer = handle_explore_in_session(
        &fixture.open(),
        &Map::new(),
        None,
        &session,
        true,
        None,
        &RefCell::default(),
    );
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
