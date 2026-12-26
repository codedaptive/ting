use super::{GraphRecord, RegistryState, StoreState};

pub(super) fn is_publishing_duplicate(state: &RegistryState, graph: &GraphRecord) -> bool {
    graph.state == StoreState::Publishing
        && graph.identity.is_some()
        && state.graphs.iter().any(|other| {
            other.state == StoreState::Published && other.identity == graph.identity
        })
}
