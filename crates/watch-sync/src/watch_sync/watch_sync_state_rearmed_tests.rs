// codechi:test zit
use std::time::Instant;

use super::watch_sync_test_support::{rescan, state};

#[test]
fn runs_again_owing_a_full_catch_up_and_keeps_the_banner() {
    let mut state = state();
    state.degrade("held".into(), true);
    state.rearmed();
    assert!(!state.stopped && !state.degraded_by_lock && state.recovering && state.needs_full);
    assert_eq!(state.degraded.as_deref(), Some("held"));
    assert_eq!(state.begin(Instant::now(), 1), Some(rescan()));
}
