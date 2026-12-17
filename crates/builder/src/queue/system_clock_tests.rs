// codechi:test zit
use std::time::{SystemTime, UNIX_EPOCH};

use super::{QueueClock, SystemClock};

#[test]
fn reads_the_wall_clock_in_milliseconds() {
    let before = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis() as u64;
    let read = SystemClock.now_ms();
    let after = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis() as u64;
    assert!(before <= read && read <= after, "{before} <= {read} <= {after}");
}
