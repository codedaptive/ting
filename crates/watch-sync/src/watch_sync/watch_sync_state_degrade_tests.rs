// codechi:test zit
use std::time::Instant;

use super::watch_sync_test_support::{changed, state};

#[test]
fn stops_and_drops_everything_owed() {
    let mut state = state();
    state.see("a.rs", 1);
    state.queue(&changed(&["a.rs"]));
    state.needs_full = true;
    state.recovering = true;
    state.retry_at = Some(Instant::now());
    (state.lock_retries, state.failure_retries) = (3, 2);
    assert_eq!(state.degrade("why".into(), true), "why");
    assert_eq!(state.degraded.as_deref(), Some("why"));
    assert!(state.stopped && state.degraded_by_lock && !state.recovering && !state.needs_full);
    assert!(state.pending.is_empty() && state.queued.is_empty() && state.retry_at.is_none());
    assert_eq!((state.lock_retries, state.failure_retries), (0, 0));
}
