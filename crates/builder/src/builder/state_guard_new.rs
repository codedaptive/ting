use std::sync::MutexGuard;

use super::service_shared::ServiceShared;
use super::service_state::ServiceState;
use super::state_guard::StateGuard;

impl<'a> StateGuard<'a> {
    pub(super) fn new(shared: &'a ServiceShared, inner: MutexGuard<'a, ServiceState>) -> Self {
        Self { shared, inner: Some(inner), dirty: false }
    }
}
