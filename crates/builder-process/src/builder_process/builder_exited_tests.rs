// codechi:test rit
use std::time::{Duration, Instant};

use serde_json::json;

use super::builder_exited::builder_exited;
use super::client_state::ClientState;
use super::running_builder::RunningBuilder;
use super::BuilderClientTimings;
use ::builder::BuilderFreshness;
use ::watch_sync::WatchSyncError;

fn running(generation: u64, started_at: Instant) -> ClientState {
    let mut state = ClientState::new(Duration::from_millis(200));
    state.child = Some(RunningBuilder { pid: 42, generation, stdin: None, started_at });
    state.up = true;
    state
}

#[test]
fn the_current_child_going_fails_its_requests_and_schedules_the_next() {
    let timings = BuilderClientTimings::default();
    let now = Instant::now();
    let mut state = running(3, now);
    state.pending.insert(1, None);
    state.pending.insert(2, Some(Ok(Some(json!(1)))));
    let fresh = BuilderFreshness { root: "/r".into(), watching: true, degraded_reason: None, recovering: false, pending_files: vec![] };
    state.fresh.insert(("/r".into(), None), fresh);
    assert!(builder_exited(&mut state, 3, now + Duration::from_millis(30), &timings, false));
    assert!(state.child.is_none() && !state.up && state.fresh.is_empty());
    assert_eq!(state.pending[&1], Some(Err(WatchSyncError::Failed("the index builder exited".into()))));
    assert_eq!(state.pending[&2], Some(Ok(Some(json!(1)))), "an answer already in is kept");
    assert_eq!(state.restart_at, Some(now + Duration::from_millis(230)));
}

#[test]
fn an_earlier_childs_exit_changes_nothing() {
    let now = Instant::now();
    let mut state = running(4, now);
    assert!(!builder_exited(&mut state, 3, now, &BuilderClientTimings::default(), false));
    assert!(state.child.is_some() && state.up && state.restart_at.is_none());
}

#[test]
fn a_stopping_client_schedules_no_restart() {
    let now = Instant::now();
    let mut state = running(1, now);
    state.stopping = true;
    assert!(builder_exited(&mut state, 1, now, &BuilderClientTimings::default(), false));
    assert_eq!(state.restart_at, None);
}

#[test]
fn idle_exit_restarts_immediately_only_for_unanswered_requests() {
    let now = Instant::now();
    let timings = BuilderClientTimings::default();
    for (pending, stopping, restart) in [(false, false, None), (true, false, Some(now)), (true, true, None)] {
        let mut state = running(1, now);
        state.stopping = stopping;
        state.backoff = Duration::from_secs(5);
        state.pending.insert(1, Some(Ok(None)));
        if pending {
            state.pending.insert(2, None);
        }
        assert!(builder_exited(&mut state, 1, now, &timings, true));
        assert_eq!(state.restart_at, restart);
        assert!(!state.up && state.child.is_none());
        assert_eq!(state.pending[&1], Some(Ok(None)));
        if pending && !stopping {
            assert_eq!(state.pending[&2], None);
        } else if stopping {
            assert_eq!(state.pending[&2], Some(Err(WatchSyncError::Failed("the index builder exited".into()))));
        }
    }
}
