// codechi:test zit
use std::time::Duration;

use super::VirtualClock;

#[test]
fn a_new_clock_reads_zero() {
    assert_eq!(*VirtualClock::new().now.lock().unwrap(), Duration::ZERO);
}
