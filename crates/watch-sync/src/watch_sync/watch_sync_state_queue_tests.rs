// codechi:test rit
use std::time::Instant;

use super::watch_sync_test_support::{changed, rescan, state};
use ::watcher::ChangeSet;

#[test]
fn every_list_is_queued_and_a_rescan_is_owed() {
    let mut state = state();
    state.queue(&ChangeSet { added: vec!["a.rs".into()], removed: vec!["c.rs".into()], ..changed(&["b.rs"]) });
    state.queue(&rescan());
    assert_eq!(state.queued.iter().collect::<Vec<_>>(), ["a.rs", "b.rs", "c.rs"]);
    assert!(state.needs_full);
}

#[test]
fn a_new_change_set_ends_a_retry_wait() {
    let mut state = state();
    state.retry_at = Some(Instant::now());
    state.queue(&changed(&["a.rs"]));
    assert_eq!(state.retry_at, None);
}

#[test]
fn a_degraded_driver_queues_nothing() {
    let mut state = state();
    state.stopped = true;
    state.queue(&rescan());
    state.queue(&changed(&["a.rs"]));
    assert!(state.queued.is_empty() && !state.needs_full);
}
