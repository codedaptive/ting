use crate::GraphKey;
use ::store::registry::{GraphRecord, RegistryState, StoreState};

pub(super) fn published_graph<'a>(state: &'a RegistryState, key: &GraphKey) -> Option<&'a GraphRecord> {
    state.graphs.iter().find(|graph| {
        graph.state == StoreState::Published && graph.identity.is_some() && GraphKey::of_record(graph) == *key
    })
}
