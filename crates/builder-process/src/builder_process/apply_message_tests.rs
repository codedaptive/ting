// codechi:test rit
use std::time::Duration;

use serde_json::json;

use super::apply_message::apply_message;
use super::client_state::ClientState;
use super::BuildEvent;
use ::builder::BuildProgress;
use ::builder::BuilderFreshness;
use ::builder::BuilderPush;
use ::builder::BuilderReply;
use ::builder::BuilderToServer;
use ::index::{IndexPhase, IndexProgress};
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

fn fresh(root: &str) -> BuilderFreshness {
    BuilderFreshness {
        root: root.into(),
        watching: true,
        caught_up: true,
        degraded_reason: None,
        recovering: false,
        pending_files: vec!["a.rs".into()],
    }
}

fn key(root: &str, folder: Option<&str>) -> (String, Option<String>) {
    (root.into(), folder.map(str::to_string))
}

#[test]
fn freshness_is_kept_before_the_root_is_held_and_released_forgets_the_root() {
    let mut state = state();
    apply_message(&mut state, BuilderToServer::Push(BuilderPush::Freshness { state: fresh("/x/r"), folder: None }));
    assert_eq!(state.fresh.get(&key("/x/r", None)), Some(&fresh("/x/r")));
    state.held.insert(key("/x/r", None), key("/x/r", None));
    apply_message(&mut state, BuilderToServer::Push(BuilderPush::Released { root: "/x/r".into(), folder: None }));
    assert!(state.held.is_empty() && state.fresh.is_empty());
}

// Each push is about the hold in its folder (SPEC rule 39): a release of one folder leaves the root's other folder.
#[test]
fn freshness_and_released_are_kept_per_folder() {
    for (released, remaining) in [(Some("cg-alt"), None), (None, Some("cg-alt"))] {
        let mut state = state();
        for folder in [None, Some("cg-alt")] {
            let push = BuilderPush::Freshness { state: fresh("/x/r"), folder: folder.map(str::to_string) };
            apply_message(&mut state, BuilderToServer::Push(push));
            state.held.insert(key("/x/r", folder), key("/x/r", folder));
        }
        assert_eq!(state.fresh.len(), 2, "{released:?}: one freshness per folder");
        let push = BuilderPush::Released { root: "/x/r".into(), folder: released.map(str::to_string) };
        apply_message(&mut state, BuilderToServer::Push(push));
        assert_eq!(state.fresh.keys().collect::<Vec<_>>(), vec![&key("/x/r", remaining)], "{released:?}");
        assert_eq!(state.held.keys().collect::<Vec<_>>(), vec![&key("/x/r", remaining)], "{released:?}");
    }
}

fn progress_push(request: u64, phase: IndexPhase, current: usize, file: Option<&str>) -> BuilderToServer {
    let progress = BuildProgress { phase, current, total: 40, current_file: file.map(str::to_string) };
    BuilderToServer::Push(BuilderPush::Progress { request, progress })
}

#[test]
fn progress_is_buffered_for_a_registered_request_only() {
    let mut state = state();
    state.progress.insert(7, Vec::new());
    for request in [7, 8] {
        let queued = BuilderToServer::Push(BuilderPush::Queued { request, jobs_ahead: 3 });
        assert!(!apply_message(&mut state, queued));
    }
    assert!(!apply_message(&mut state, progress_push(7, IndexPhase::Parsing, 12, Some("src/a.rs"))));
    assert!(!apply_message(&mut state, progress_push(8, IndexPhase::Parsing, 13, Some("src/b.rs"))));
    assert!(!apply_message(&mut state, progress_push(7, IndexPhase::Storing, 0, None)));
    let expected = vec![
        BuildEvent::Queued { jobs_ahead: 3 },
        BuildEvent::Progress(IndexProgress {
            phase: IndexPhase::Parsing,
            current: 12,
            total: 40,
            current_file: Some("src/a.rs".into()),
        }),
        BuildEvent::Progress(IndexProgress { phase: IndexPhase::Storing, current: 0, total: 40, current_file: None }),
    ];
    assert_eq!(state.progress.get(&7), Some(&expected));
    assert!(!state.progress.contains_key(&8), "an unregistered request's progress is dropped");
}

#[test]
fn freshness_push_preserves_caught_up_and_defaults_missing_to_false() {
    let push = BuilderToServer::Push(BuilderPush::Freshness { state: fresh("/x/r"), folder: None });
    let mut wire = serde_json::to_value(push).unwrap();
    assert_eq!(wire["state"]["caughtUp"], true);
    let mut client = state();
    apply_message(&mut client, serde_json::from_value(wire.clone()).unwrap());
    assert!(client.fresh[&key("/x/r", None)].caught_up);
    wire["state"].as_object_mut().unwrap().remove("caughtUp");
    apply_message(&mut client, serde_json::from_value(wire).unwrap());
    assert!(!client.fresh[&key("/x/r", None)].caught_up);
}
