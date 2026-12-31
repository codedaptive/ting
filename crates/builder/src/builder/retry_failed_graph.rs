use super::hold_key::HoldKey;
use super::service_state::ServiceState;

pub(super) fn retry_failed_graph(state: &mut ServiceState, key: &HoldKey) {
    if let Some(graph) = state.graph_waits.get(key).cloned() {
        state.graph_failed.remove(&graph);
    }
}
