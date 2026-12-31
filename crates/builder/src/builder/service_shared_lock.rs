use super::state_guard::StateGuard;
use super::service_shared::ServiceShared;

impl ServiceShared {
    pub(super) fn lock(&self) -> StateGuard<'_> {
        StateGuard::new(self, self.state.lock().unwrap_or_else(|e| e.into_inner()))
    }
}
