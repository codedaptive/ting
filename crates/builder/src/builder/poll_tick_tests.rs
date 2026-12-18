// codechi:test rit
use std::time::Instant;

use super::builder_test_support::{default_key, idle_shared};
use super::hold::Hold;
use super::hold_phase::HoldPhase;
use super::poll_tick::poll_tick;
use crate::JobKind;

#[test]
fn a_failed_hold_is_released_even_with_an_open_queued() {
    let (shared, _) = idle_shared("poll-tick-failed");
    let key = default_key("/failed");
    let hold = Hold { phase: HoldPhase::Failed("open failed".into()), ..Hold::opening(1) };
    shared.lock().holds.insert(key.clone(), hold);
    shared.lock().queue.enqueue(JobKind::Open, &key.root, None, &[]).unwrap();
    poll_tick(&shared, Instant::now());
    assert!(!shared.lock().holds.contains_key(&key));
}
