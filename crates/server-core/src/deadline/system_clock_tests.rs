use super::{Clock, SystemClock};
use std::time::Instant;

#[test]
fn zut_system_clock_reads_the_current_time() {
    let before = Instant::now();
    let read = SystemClock.now();
    assert!(before <= read && read <= Instant::now(), "{read:?}");
}
