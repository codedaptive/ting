use std::time::Duration;

use super::state_guard::StateGuard;
use super::service_shared::ServiceShared;

impl ServiceShared {
    pub(super) fn wait<'a>(&self, mut guard: StateGuard<'a>, timeout: Duration) -> StateGuard<'a> {
        guard.with_unlocked(|inner| self.changed.wait_timeout(inner, timeout).unwrap_or_else(|e| e.into_inner()));
        guard
    }
}
