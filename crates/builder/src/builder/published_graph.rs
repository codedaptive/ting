use super::graph_identity_fields_of::graph_identity_fields_of;
use crate::GraphKey;
use ::store::identity::graph_identity;
use ::store::registry::{GraphRecord, RegistryState, StoreState};

pub(super) fn published_graph<'a>(
    state: &'a RegistryState,
    key: &GraphKey,
    outside_inputs_digest: &str,
) -> Option<&'a GraphRecord> {
    let identity = graph_identity(&graph_identity_fields_of(key, outside_inputs_digest));
    state.graphs.iter().find(|graph| {
        graph.state == StoreState::Published
            && graph.identity.as_deref() == Some(identity.as_str())
            && GraphKey::of_record(graph) == *key
    })
}
