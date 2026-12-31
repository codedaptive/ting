use std::sync::TryLockError;

use super::state_guard::StateGuard;
use super::service_shared::ServiceShared;

impl ServiceShared {
    pub(super) fn try_lock_state(&self) -> Option<StateGuard<'_>> {
        let guard = match self.state.try_lock() {
            Ok(guard) => guard,
            Err(TryLockError::WouldBlock) => return None,
            Err(TryLockError::Poisoned(e)) => e.into_inner(),
        };
        Some(StateGuard::new(self, guard))
    }
}
