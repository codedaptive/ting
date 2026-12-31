use std::ops::DerefMut;

use super::service_state::ServiceState;
use super::state_guard::StateGuard;

impl DerefMut for StateGuard<'_> {
    fn deref_mut(&mut self) -> &mut ServiceState {
        self.dirty = true;
        let Some(state) = self.inner.as_deref_mut() else { unreachable!() };
        state
    }
}
