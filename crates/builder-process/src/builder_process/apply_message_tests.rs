// codechi:test rit
use std::time::Duration;

use serde_json::json;

use super::apply_message::apply_message;
use super::client_state::ClientState;
use ::builder::BuilderPush;
use ::builder::BuilderReply;
use ::builder::BuilderToServer;
use ::watch_sync::WatchSyncError;

fn state() -> ClientState {
    ClientState::new(Duration::from_millis(200))
}

fn reply(id: u64, ok: bool, error_name: Option<&str>) -> BuilderToServer {
    BuilderToServer::Reply(BuilderReply {
        id,
        ok,
        result: ok.then(|| json!({ "filesChanged": 2 })),
        error: (!ok).then(|| "held elsewhere".to_string()),
        error_name: error_name.map(str::to_string),
    })
}

#[test]
fn a_reply_answers_its_waiting_request_and_nothing_else() {
    let mut state = state();
    state.pending.insert(1, None);
    state.pending.insert(2, None);
    state.pending.insert(3, None);
    assert!(!apply_message(&mut state, reply(1, true, None)));
    apply_message(&mut state, reply(2, false, Some("LockUnavailableError")));
    apply_message(&mut state, reply(3, false, Some("Error")));
    apply_message(&mut state, reply(9, true, None));
    assert_eq!(state.pending[&1], Some(Ok(Some(json!({ "filesChanged": 2 })))));
    assert_eq!(state.pending[&2], Some(Err(WatchSyncError::LockUnavailable("held elsewhere".into()))));
    assert_eq!(state.pending[&3], Some(Err(WatchSyncError::Failed("held elsewhere".into()))));
    assert!(!state.pending.contains_key(&9));
}

// A not-held wire reply becomes the distinct client error with its message intact.
#[test]
fn s139_not_held_reply_becomes_not_held() {
    let mut state = state();
    state.pending.insert(4, None);
    apply_message(&mut state, BuilderToServer::Reply(BuilderReply {
        id: 4,
        ok: false,
        result: None,
        error: Some("/x/r is not held by the index builder".into()),
        error_name: Some("NotHeldError".into()),
    }));
    assert_eq!(state.pending[&4], Some(Err(WatchSyncError::NotHeld("/x/r is not held by the index builder".into()))));
}

// The builder's JSON reply shape survives decoding into the client's not-held error.
#[test]
fn s139_serialized_not_held_reply_reaches_client() {
    let line = r#"{"id":7,"ok":false,"error":"/r is not held by the index builder","errorName":"NotHeldError"}"#;
    let outgoing = BuilderToServer::Reply(BuilderReply {
        id: 7,
        ok: false,
        result: None,
        error: Some("/r is not held by the index builder".into()),
        error_name: Some("NotHeldError".into()),
    });
    assert_eq!(serde_json::to_value(outgoing).unwrap(), serde_json::from_str::<serde_json::Value>(line).unwrap());
    let mut state = state();
    state.pending.insert(7, None);
    apply_message(&mut state, serde_json::from_str::<BuilderToServer>(line).unwrap());
    assert_eq!(state.pending[&7], Some(Err(WatchSyncError::NotHeld("/r is not held by the index builder".into()))));
}

// A generic wire error stays Failed, even when its text resembles not-held.
#[test]
fn s139_generic_reply_stays_failed() {
    let mut state = state();
    state.pending.insert(5, None);
    apply_message(&mut state, BuilderToServer::Reply(BuilderReply {
        id: 5,
        ok: false,
        result: None,
        error: Some("/x/r is not held by the index builder".into()),
        error_name: Some("Error".into()),
    }));
    assert_eq!(state.pending[&5], Some(Err(WatchSyncError::Failed("/x/r is not held by the index builder".into()))));
}

// Wire lock contention stays LockUnavailable.
#[test]
fn s139_lock_unavailable_reply_stays_lock_unavailable() {
    let mut state = state();
    state.pending.insert(6, None);
    apply_message(&mut state, reply(6, false, Some("LockUnavailableError")));
    assert_eq!(state.pending[&6], Some(Err(WatchSyncError::LockUnavailable("held elsewhere".into()))));
}

#[test]
fn ready_marks_the_builder_up_and_asks_for_the_resend() {
    let mut state = state();
    assert!(apply_message(&mut state, BuilderToServer::Push(BuilderPush::Ready { pid: 4 })));
    assert!(state.up);
}
