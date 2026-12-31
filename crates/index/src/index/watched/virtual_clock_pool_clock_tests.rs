// codechi:test zit
use std::sync::Mutex;
use std::time::Duration;

use super::{PoolClock, VirtualClock};

#[test]
fn starts_at_zero_and_moves_only_by_each_skip() {
    let clock = VirtualClock::new();
    assert_eq!(clock.now(), Duration::ZERO);
    assert!(clock.skip(Duration::from_millis(50)));
    assert!(clock.skip(Duration::from_millis(100)));
    assert_eq!(clock.now(), Duration::from_millis(150));
}

#[test]
fn now_reads_the_clocks_time_without_moving_it() {
    let clock = VirtualClock { now: Mutex::new(Duration::from_secs(7)) };
    assert_eq!(clock.now(), Duration::from_secs(7));
    assert_eq!(clock.now(), Duration::from_secs(7));
}

#[test]
fn a_skip_moves_on_from_the_current_time() {
    let clock = VirtualClock { now: Mutex::new(Duration::from_secs(7)) };
    assert!(clock.skip(Duration::from_secs(3)));
    assert_eq!(clock.now(), Duration::from_secs(10));
}
