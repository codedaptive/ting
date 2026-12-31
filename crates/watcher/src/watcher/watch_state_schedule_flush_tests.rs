// codechi:test rit
use std::time::{Duration, Instant};

use super::watcher_test_support::state_for;
use ::repo_state::git::temp_dir;

#[test]
fn each_event_pushes_the_emission_back() {
    let root = temp_dir("schedule-flush");
    let (mut state, _) = state_for(&root, Duration::from_millis(1000));
    let t0 = Instant::now();
    state.schedule_flush(t0);
    assert_eq!(state.flush_at, Some(t0 + Duration::from_millis(300)));
    for f in ["a", "b", "c"] {
        state.pending.record(f, false);
    }
    state.schedule_flush(t0 + Duration::from_millis(100));
    assert_eq!(state.flush_at, Some(t0 + Duration::from_millis(1100)));
}
