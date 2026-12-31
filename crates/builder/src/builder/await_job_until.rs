use std::time::Instant;

use super::await_registered_job::await_registered_job;
use super::job_outcome::JobOutcome;
use super::service_shared::ServiceShared;
use super::service_state::ServiceState;
use super::state_guard::StateGuard;

pub(super) fn await_job_until<'a>(
    shared: &'a ServiceShared,
    mut state: StateGuard<'a>,
    id: &str,
    deadline: Option<Instant>,
    abandon: &dyn Fn(&ServiceState) -> Option<String>,
) -> (StateGuard<'a>, JobOutcome) {
    *state.waiters.entry(id.to_owned()).or_default() += 1;
    await_registered_job(shared, state, id, deadline, abandon)
}
