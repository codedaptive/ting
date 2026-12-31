//! Polls a condition until it holds or the bound passes. Returns whether it held.
use std::thread;
use std::time::{Duration, Instant};

pub fn wait_until(secs: u64, mut cond: impl FnMut() -> bool) -> bool {
    let end = Instant::now() + Duration::from_secs(secs);
    while !cond() {
        if Instant::now() >= end {
            return false;
        }
        thread::sleep(Duration::from_millis(50));
    }
    true
}
