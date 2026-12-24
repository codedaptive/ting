use super::hold_key::HoldKey;
use super::hold_phase::HoldPhase;
use super::service_state::ServiceState;
use super::settle_owed::settle_owed;
use crate::{JobKind, QueuedJob};

pub(super) fn record_deadline_failure(
    state: &mut ServiceState,
    job: &QueuedJob,
    text: &str,
) -> Option<String> {
    let key = HoldKey { root: job.root.clone(), folder: job.folder.clone() };
    let opened = job.kind == JobKind::Open
        && state
            .holds
            .get(&key)
            .is_some_and(|hold| matches!(hold.phase, HoldPhase::Held | HoldPhase::Foreign { .. }));
    if opened || !matches!(job.kind, JobKind::Open | JobKind::Seed | JobKind::ColdBuild) {
        return None;
    }
    state.layer_failures.insert(key.clone(), text.to_owned());
    settle_owed(state, &key);
    if job.kind != JobKind::Open {
        return None;
    }
    if state
        .queue
        .find_waiting(|next| {
            next.kind == JobKind::Open && next.root == key.root && next.folder == key.folder
        })
        .is_some()
    {
        return None;
    }
    let hold = state.holds.get_mut(&key).filter(|hold| hold.phase == HoldPhase::Opening)?;
    hold.phase = HoldPhase::Failed(text.to_owned());
    Some(format!("Could not hold {}: {text}", job.root))
}
