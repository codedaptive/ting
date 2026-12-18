use super::hold::Hold;
use super::hold_key::HoldKey;
use super::service_shared::ServiceShared;
use super::service_state::ServiceState;
use crate::JobKind;

pub(super) fn queue_open(_shared: &ServiceShared, state: &mut ServiceState, key: &HoldKey) -> Result<u64, String> {
    let generation = state.next_generation;
    state.next_generation += 1;
    state.queue.enqueue(JobKind::Open, &key.root, key.folder.as_deref(), &[]).map_err(|e| e.to_string())?;
    state.holds.insert(key.clone(), Hold::opening(generation));
    Ok(generation)
}
