use std::ops::{Deref, DerefMut};
use std::sync::MutexGuard;

use super::service_shared::ServiceShared;
use super::service_state::ServiceState;

pub(super) struct StateGuard<'a> {
    shared: &'a ServiceShared,
    inner: Option<MutexGuard<'a, ServiceState>>,
    dirty: bool,
}

impl<'a> StateGuard<'a> {
    pub(super) fn new(shared: &'a ServiceShared, inner: MutexGuard<'a, ServiceState>) -> Self {
        Self { shared, inner: Some(inner), dirty: false }
    }

    fn publish(&mut self) {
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

impl Deref for StateGuard<'_> {
    type Target = ServiceState;

    fn deref(&self) -> &ServiceState {
        let Some(state) = self.inner.as_deref() else { unreachable!() };
        state
    }
}

impl DerefMut for StateGuard<'_> {
    fn deref_mut(&mut self) -> &mut ServiceState {
        self.dirty = true;
        let Some(state) = self.inner.as_deref_mut() else { unreachable!() };
        state
    }
}

impl Drop for StateGuard<'_> {
    fn drop(&mut self) {
        self.publish();
    }
}
