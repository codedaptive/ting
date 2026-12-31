use ::store::registry::{GraphRecord, RegistryState, StoreState};

pub fn recorded_pinned_graph<'a>(
    state: &'a RegistryState,
    pins: &[String],
    branch: &str,
    parent: Option<&str>,
) -> Option<&'a GraphRecord> {
    state
        .graphs
        .iter()
        .filter(|graph| {
            graph.parent.as_deref() == parent
                && graph.branches.iter().any(|b| b == branch)
                && graph.identity.as_ref().is_some_and(|id| pins.contains(id))
                && !matches!(graph.state, StoreState::Preparing | StoreState::Publishing)
        })
        .max_by_key(|graph| graph.graph_id)
}
