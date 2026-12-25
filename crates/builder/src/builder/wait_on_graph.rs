use super::base_wait::Wait;
use super::graph_need::GraphNeed;
use super::hold_key::HoldKey;
use super::service_state::ServiceState;
use crate::JobKind;

pub(super) fn wait_on_graph(state: &mut ServiceState, key: &HoldKey, need: Option<GraphNeed>) -> Result<Wait, String> {
    let need = match need {
        None | Some(GraphNeed::Unread(_)) => return Ok(Wait::Blocked),
        Some(need) => need,
    };
    let layer_job = state
        .queue
        .find_waiting(|job| {
            job.root == key.root && job.folder == key.folder && matches!(job.kind, JobKind::Open | JobKind::ColdBuild)
        })
        .map(|job| job.id.clone());
    let GraphNeed::Prepare(target, from_nothing) = need else {
        state.graph_waits.remove(key);
        if let Some(id) = &layer_job {
            state.queue.drop_graph_need(id);
        }
        return Ok(Wait::Ready);
    };
    let graph = target.key();
    let queue = !state.graph_failed.contains(&graph) && state.queue.graph_job(&graph).is_none();
    if queue {
        state.queue.enqueue_graph(&target, from_nothing).map_err(|error| error.to_string())?;
    }
    if let Some(id) = &layer_job {
        state.queue.need_graph(id, graph.clone());
    }
    state.graph_waits.insert(key.clone(), graph);
    Ok(if queue { Wait::Queued } else { Wait::Blocked })
}
