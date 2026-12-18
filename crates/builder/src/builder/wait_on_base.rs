use super::base_wait::Wait;
use super::hold_key::HoldKey;
use super::hold_phase::HoldPhase;
use super::queue_cold_build::enqueue_cold_build;
use super::queue_open::queue_open;
use super::request_base::request_base;
use super::request_layer_build::request_layer_build;
use super::service_state::ServiceState;
use crate::registry::ProjectKind;
use crate::JobKind;

pub(super) fn wait_on_base(
    state: &mut ServiceState,
    key: HoldKey,
    base: &HoldKey,
    kind: Option<ProjectKind>,
    busy: bool,
) -> Result<Wait, String> {
    let underway = base_underway(state, base, kind, busy);
    if !busy {
        state.base_moving.remove(&key);
        if kind.is_none() && !underway {
            state.base_requests.remove(&key);
            return Ok(Wait::Ready);
        }
    }
    let claimed = state.building.contains(base);
    if !request_base(&mut state.base_requests, key, base, underway, claimed, busy) {
        return Ok(Wait::Blocked);
    }
    queue_base(state, base, kind)
}

fn base_underway(state: &ServiceState, base: &HoldKey, kind: Option<ProjectKind>, busy: bool) -> bool {
    state.queue.find_queued(|job| {
        if job.root != base.root || job.folder != base.folder {
            return false;
        }
        busy || job.kind.is_cold() || job.kind == JobKind::Seed
            || (job.kind == JobKind::Open
                && (kind == Some(ProjectKind::Overlay) || state.queue.on_overlay(&job.id)))
    }).is_some()
}

fn queue_base(state: &mut ServiceState, base: &HoldKey, kind: Option<ProjectKind>) -> Result<Wait, String> {
    match kind {
        Some(ProjectKind::Overlay) => request_layer_build(state, base)?,
        Some(ProjectKind::Index) => {
            enqueue_cold_build(state, base, false).map_err(|error| error.message().to_owned())?;
        }
        None => match state.holds.get(base).map(|hold| &hold.phase) {
            None | Some(HoldPhase::Failed(_)) => { queue_open(state, base)?; }
            Some(HoldPhase::Held) => {
                state.queue.enqueue(JobKind::CatchUp, &base.root, base.folder.as_deref(), &[])
                    .map_err(|error| error.to_string())?;
            }
            _ => return Ok(Wait::Blocked),
        },
    }
    Ok(Wait::Queued)
}
