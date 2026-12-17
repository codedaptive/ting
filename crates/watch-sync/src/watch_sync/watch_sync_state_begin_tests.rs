// codechi:test rit
use std::time::{Duration, Instant};

use super::watch_sync_state_begin::SCOPED_SYNC_MAX_PENDING;
use super::watch_sync_test_support::{changed, rescan, state};
use ::watcher::ChangeSet;

#[test]
fn nothing_owed_starts_nothing() {
    let mut state = state();
    assert_eq!(state.begin(Instant::now(), 1), None);
}

#[test]
fn queued_paths_run_a_scoped_sync_of_exactly_them() {
    let mut state = state();
    state.queue(&ChangeSet { added: vec!["b.rs".into()], removed: vec!["a.rs".into()], ..changed(&["c.rs"]) });
    let run = state.begin(Instant::now(), 7).unwrap();
    assert_eq!(run, changed(&["a.rs", "b.rs", "c.rs"]), "all three lists, as names for the engine to settle");
    let flight = state.in_flight.clone().unwrap();
    assert_eq!((flight.paths.unwrap().len(), flight.started_ms), (3, 7));
    assert!(state.queued.is_empty());
}

#[test]
fn a_rescan_request_runs_a_full_sync_and_consumes_the_queue() {
    let mut state = state();
    state.queue(&changed(&["a.rs"]));
    state.queue(&rescan());
    assert_eq!(state.begin(Instant::now(), 1), Some(rescan()));
    assert!(!state.needs_full && state.queued.is_empty());
    assert_eq!(state.in_flight.as_ref().unwrap().paths, None);
}

#[test]
fn past_the_ceiling_a_burst_runs_one_full_sync() {
    let mut state = state();
    let at_ceiling: Vec<String> = (0..SCOPED_SYNC_MAX_PENDING).map(|i| format!("f{i}.rs")).collect();
    state.queue(&ChangeSet { changed: at_ceiling.clone(), ..ChangeSet::default() });
    assert!(!state.begin(Instant::now(), 1).unwrap().full_rescan, "500 paths are still scoped");
    let mut state = super::watch_sync_test_support::state();
    let over: Vec<String> = (0..=SCOPED_SYNC_MAX_PENDING).map(|i| format!("f{i}.rs")).collect();
    state.queue(&ChangeSet { changed: over, ..ChangeSet::default() });
    assert_eq!(state.begin(Instant::now(), 1), Some(rescan()));
    assert_eq!(SCOPED_SYNC_MAX_PENDING, 500);
}

#[test]
fn a_running_sync_a_retry_wait_or_a_degrade_holds_the_next_one() {
    let mut state = state();
    let now = Instant::now();
    state.queue(&changed(&["a.rs"]));
    state.begin(now, 1).unwrap();
    state.queue(&changed(&["b.rs"]));
    assert_eq!(state.begin(now, 2), None, "one sync at a time");
    state.in_flight = None;
    state.retry_at = Some(now + Duration::from_millis(50));
    assert_eq!(state.begin(now, 2), None, "the retry wait has not passed");
    assert!(state.begin(now + Duration::from_millis(50), 3).is_some(), "it has now");
    state.in_flight = None;
    state.queue(&changed(&["c.rs"]));
    state.stopped = true;
    assert_eq!(state.begin(now, 4), None, "degraded");
}
