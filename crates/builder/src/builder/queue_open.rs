use super::hold::Hold;
use super::hold_key::HoldKey;
use super::service_state::ServiceState;
use crate::JobKind;

pub(super) fn queue_open(state: &mut ServiceState, key: &HoldKey) -> Result<u64, String> {
    let generation = state.next_generation;
    state.next_generation += 1;
    let waiting = state.queue.find_waiting(|job| {
        job.kind == JobKind::Open && job.root == key.root && job.folder == key.folder
    });
    if waiting.is_none() {
        state.queue.enqueue(JobKind::Open, &key.root, key.folder.as_deref(), &[]).map_err(|e| e.to_string())?;
    }
    state.holds.insert(key.clone(), Hold::opening(generation));
    Ok(generation)
}
