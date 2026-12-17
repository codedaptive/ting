// codechi:test zit
use std::time::{Duration, Instant};

use super::{PoolClock, SystemClock};

#[test]
fn never_skips_a_wait() {
    assert!(!SystemClock::new().skip(Duration::from_secs(3600)));
}

#[test]
fn now_never_goes_backwards() {
    let clock = SystemClock::new();
    let mut last = clock.now();
    for _ in 0..1000 {
        let reading = clock.now();
        assert!(reading >= last);
        last = reading;
    }
}

#[test]
fn now_is_the_time_since_the_clocks_start() {
    let clock = SystemClock { start: Instant::now().checked_sub(Duration::from_secs(10)).unwrap() };
    assert!(clock.now() >= Duration::from_secs(10));
}
