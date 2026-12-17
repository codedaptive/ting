// codechi:test zit
use std::time::Instant;

use super::watch_sync_test_support::{changed, state};

#[test]
fn the_retry_wait_counts_only_while_work_waits_on_it() {
    let mut state = state();
    let at = Instant::now();
    state.retry_at = Some(at);
    assert_eq!(state.next_deadline(), None, "nothing owed");
    state.queue(&changed(&["a.rs"]));
    state.retry_at = Some(at);
    assert_eq!(state.next_deadline(), Some(at));
    state.stopped = true;
    assert_eq!(state.next_deadline(), None, "degraded");
}
