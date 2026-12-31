use std::sync::MutexGuard;

use super::service_shared::ServiceShared;
use super::service_state::ServiceState;

pub(super) struct StateGuard<'a> {
    pub(super) shared: &'a ServiceShared,
    pub(super) inner: Option<MutexGuard<'a, ServiceState>>,
    pub(super) dirty: bool,
}
