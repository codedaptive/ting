use std::time::{Duration, Instant};

use super::service_shared::ServiceShared;

pub(super) fn wait_cold_build_delay(shared: &ServiceShared, id: &str, delay: Duration, mut parking: impl FnMut()) -> bool {
    let deadline = Instant::now() + delay;
    let mut state = shared.lock();
    while !state.stopping && !state.cancelled(id) {
        let now = Instant::now();
        if now >= deadline {
            return false;
        }
        parking();
        state = shared.wait(state, deadline - now);
    }
    true
}
