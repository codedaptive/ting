use std::time::Duration;

use super::await_job_until::await_job_until;
use super::hold_key::HoldKey;
use super::queued_job::queued_job;
use super::service_shared::ServiceShared;
use super::state_guard::StateGuard;
use super::under_way_end::UnderWayEnd;

const RECHECK: Duration = Duration::from_secs(1);

pub(super) fn await_work_under_way<'a>(
    shared: &'a ServiceShared,
    mut state: StateGuard<'a>,
    key: &HoldKey,
) -> UnderWayEnd<'a> {
    loop {
        if let Some(id) = queued_job(&state, key) {
            let (state, outcome) = await_job_until(shared, state, &id, None, &|_| None);
            return UnderWayEnd::JobEnded { state, id, outcome };
        }
        if !state.building.contains(key) {
            return UnderWayEnd::NothingQueued;
        }
        if state.stopping {
            return UnderWayEnd::Stopping;
        }
        state = shared.wait(state, RECHECK);
    }
}
