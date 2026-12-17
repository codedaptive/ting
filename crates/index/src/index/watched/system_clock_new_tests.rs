// codechi:test zit
use std::time::Instant;

use super::{PoolClock, SystemClock};

#[test]
fn starts_at_the_moment_of_the_call() {
    let before = Instant::now();
    let clock = SystemClock::new();
    let after = Instant::now();
    assert!(before <= clock.start && clock.start <= after);
}

#[test]
fn a_later_clock_counts_from_its_own_creation() {
    let earlier = SystemClock::new();
    let later = SystemClock::new();
    let later_reading = later.now();
    assert!(later_reading <= earlier.now());
}
