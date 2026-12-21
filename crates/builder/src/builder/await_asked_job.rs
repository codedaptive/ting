use std::time::Instant;

use super::await_job_until::await_job_until;
use super::job_outcome::JobOutcome;
use super::service_shared::ServiceShared;
use super::service_state::ServiceState;
use super::state_guard::StateGuard;

pub(super) fn await_asked_job<'a>(
    shared: &'a ServiceShared,
    mut state: StateGuard<'a>,
    id: &str,
    deadline: Option<Instant>,
    abandon: &dyn Fn(&ServiceState) -> Option<String>,
) -> (StateGuard<'a>, JobOutcome) {
    state.queue.ask_job(id);
    await_job_until(shared, state, id, deadline, abandon)
}
