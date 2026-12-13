//! `HousekeepingTimer::stop`.

use super::HousekeepingTimer;
use std::sync::PoisonError;

impl HousekeepingTimer {
    /// Starts no pass after this and returns once the timer's thread has ended: at once while it waits for the
    /// next tick, or when the pass running now finishes, as the fork's stop lets a running pass finish. Repeat
    /// calls return at once.
    pub fn stop(&self) {
        let (flag, wake) = &*self.stopped;
        *flag.lock().unwrap_or_else(PoisonError::into_inner) = true;
        wake.notify_all();
        if let Some(thread) = self.thread.lock().unwrap_or_else(PoisonError::into_inner).take() {
            let _ = thread.join();
        }
    }
}
