use super::await_job_until::await_job_until;
use super::job_outcome::JobOutcome;
use super::service_shared::ServiceShared;
use super::service_state::ServiceState;
use super::state_guard::StateGuard;

pub(super) fn await_job<'a>(
    shared: &'a ServiceShared,
    state: StateGuard<'a>,
    id: &str,
    abandon: &dyn Fn(&ServiceState) -> Option<String>,
) -> (StateGuard<'a>, JobOutcome) {
    await_job_until(shared, state, id, None, abandon)
}
