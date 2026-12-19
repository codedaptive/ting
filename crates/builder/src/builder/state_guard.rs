use std::sync::MutexGuard;

use super::service_shared::ServiceShared;
use super::service_state::ServiceState;

pub(super) struct StateGuard<'a> {
    shared: &'a ServiceShared,
    pub(super) inner: Option<MutexGuard<'a, ServiceState>>,
    pub(super) dirty: bool,
}

impl<'a> StateGuard<'a> {
    pub(super) fn new(shared: &'a ServiceShared, inner: MutexGuard<'a, ServiceState>) -> Self {
        Self { shared, inner: Some(inner), dirty: false }
    }

    pub(super) fn publish(&mut self) {
        if self.dirty {
            self.dirty = false;
            self.shared.publish_status(self);
        }
    }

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
