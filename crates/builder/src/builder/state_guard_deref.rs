use std::ops::Deref;

use super::service_state::ServiceState;
use super::state_guard::StateGuard;

impl Deref for StateGuard<'_> {
    type Target = ServiceState;

    fn deref(&self) -> &ServiceState {
        let Some(state) = self.inner.as_deref() else { unreachable!() };
        state
    }
}
