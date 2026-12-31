use super::state_guard::StateGuard;
use super::service_shared::ServiceShared;

impl ServiceShared {
    pub(super) fn wait_for_change<'a>(&self, mut guard: StateGuard<'a>) -> StateGuard<'a> {
        guard.with_unlocked(|inner| (self.changed.wait(inner).unwrap_or_else(|e| e.into_inner()), ()));
        guard
    }
}
