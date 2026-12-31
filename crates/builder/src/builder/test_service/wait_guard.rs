use std::sync::{Condvar, MutexGuard};
use std::time::Duration;

use super::super::state_guard::StateGuard;

pub(super) trait WaitGuard: std::ops::Deref + Sized {
    fn wait(self, changed: &Condvar, timeout: Duration) -> Self;
}

impl<T> WaitGuard for MutexGuard<'_, T> {
    fn wait(self, changed: &Condvar, timeout: Duration) -> Self {
        changed.wait_timeout(self, timeout).unwrap_or_else(|e| e.into_inner()).0
    }
}

impl WaitGuard for StateGuard<'_> {
    fn wait(mut self, changed: &Condvar, timeout: Duration) -> Self {
        self.with_unlocked(|guard| (guard.wait(changed, timeout), ()));
        self
    }
}
