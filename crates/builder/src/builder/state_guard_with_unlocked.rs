use std::sync::MutexGuard;

use super::service_state::ServiceState;
use super::state_guard::StateGuard;

impl<'a> StateGuard<'a> {
    pub(super) fn with_unlocked<T>(
        &mut self,
        wait: impl FnOnce(MutexGuard<'a, ServiceState>) -> (MutexGuard<'a, ServiceState>, T),
    ) -> T {
        self.publish();
        let Some(inner) = self.inner.take() else { unreachable!() };
        let (inner, result) = wait(inner);
        self.inner = Some(inner);
        result
    }
}
