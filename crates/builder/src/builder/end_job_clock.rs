use super::service_state::ServiceState;

pub(super) fn end_job_clock(state: &mut ServiceState, id: &str) {
    if let Some(clock) = state.job_clocks.get_mut(id) {
        clock.ended = true;
    }
}
