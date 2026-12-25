use super::service_state::ServiceState;

pub(super) fn end_job_clock(state: &mut ServiceState, id: &str, committed: bool) -> bool {
    let Some(clock) = state.job_clocks.get_mut(id) else { return false };
    clock.ended = true;
    if committed {
        clock.stop = None;
    }
    clock.stop.is_some()
}
