use std::time::{Duration, Instant};
use watch_sync_schedule::WatchSyncState;

#[test]
fn permanent_stop() {
    let mut state = WatchSyncState::new(Duration::ZERO);
    state.see("file", 1);
    state.clear_pending();
    assert!(state.pending_files().is_empty());
    state.degrade("held".into(), true);
    state.stop();
    assert_eq!(state.degraded_reason(), Some("held"));
    assert!(!state.rearm(Instant::now()));
    assert!(state.is_stopped());
}
