//! `HousekeepingTimer::start`.

use super::HousekeepingTimer;
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::time::{Duration, Instant};

impl HousekeepingTimer {
    /// Runs `pass` every `every`, the first time one interval from now, on a thread of its own; None (housekeeping
    /// off) starts nothing and returns None. The fork's timer is unref'd so it never keeps the process alive; this
    /// thread is ended by `stop` instead.
    pub fn start(every: Option<Duration>, pass: Arc<dyn Fn() + Send + Sync>) -> Option<HousekeepingTimer> {
        let every = every?;
        let stopped = Arc::new((Mutex::new(false), Condvar::new()));
        let shared = stopped.clone();
        let thread = std::thread::spawn(move || {
            while wait_interval(&shared, every) {
                pass();
            }
        });
        Some(HousekeepingTimer { stopped, thread: Mutex::new(Some(thread)) })
    }
}

/// Waits `every` or until stopped; true when the interval elapsed with the timer still running. An interval too
/// long to add to the clock waits for the stop alone.
fn wait_interval(stopped: &(Mutex<bool>, Condvar), every: Duration) -> bool {
    let (flag, wake) = stopped;
    let deadline = Instant::now().checked_add(every);
    let mut is_stopped = flag.lock().unwrap_or_else(PoisonError::into_inner);
    while !*is_stopped {
        let Some(deadline) = deadline else {
            is_stopped = wake.wait(is_stopped).unwrap_or_else(PoisonError::into_inner);
            continue;
        };
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return true;
        }
        is_stopped = wake.wait_timeout(is_stopped, left).unwrap_or_else(PoisonError::into_inner).0;
    }
    false
}
