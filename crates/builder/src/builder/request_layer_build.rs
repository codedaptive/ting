use super::hold_key::HoldKey;
use super::hold_phase::HoldPhase;
use super::queue_open::queue_open;
use super::service_state::ServiceState;
use super::sync_work_queued::sync_work_queued;
use crate::JobKind;

pub(super) fn request_layer_build(state: &mut ServiceState, key: &HoldKey) -> Result<(), String> {
    if state.stopping {
        return Err("the index builder is stopping".into());
    }
    let Some(hold) = state.holds.get(key) else {
        return queue_open(state, key).map(|_| ());
    };
    if hold.closed {
        state.layer_builds_owed.insert(key.clone());
        return Ok(());
    }
    if matches!(hold.phase, HoldPhase::Failed(_)) {
        return queue_open(state, key).map(|_| ());
    }
    let under_way =
        hold.owner && !state.layer_failures.contains_key(key) && sync_work_queued(state, key, false);
    if under_way {
        state.layer_builds_owed.insert(key.clone());
        return Ok(());
    }
    if state.queue.find_waiting(|job| {
        job.kind == JobKind::Open && job.root == key.root && job.folder == key.folder
    }).is_none() {
        state.queue.enqueue(JobKind::Open, &key.root, key.folder.as_deref(), &[]).map_err(|e| e.to_string())?;
    } else if hold.phase == HoldPhase::Opening {
        return Ok(());
    }
    state.layer_builds_owed.insert(key.clone());
    Ok(())
}
