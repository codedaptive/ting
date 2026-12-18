use std::sync::MutexGuard;
use std::time::Duration;

use super::service_shared::ServiceShared;
use super::service_state::ServiceState;

const IDLE_RECHECK: Duration = Duration::from_secs(1);

pub(super) fn wait_for_jobs<'a>(
    shared: &ServiceShared,
    state: MutexGuard<'a, ServiceState>,
) -> MutexGuard<'a, ServiceState> {
    let now = shared.options.clock.now_ms();
    let wait = state.queue.ready_at()
        .filter(|&at| at > now)
        .map_or(IDLE_RECHECK, |at| Duration::from_millis(at - now));
    shared.wait(state, wait)
}
