use crate::GraphTarget;
use ::store::registry::{GraphRecord, RegistryState, StoreState};

pub(super) fn newest_graph_source<'a>(state: &'a RegistryState, target: &GraphTarget) -> Option<&'a GraphRecord> {
    let newest = state.branches.iter().filter(|newest| {
        newest.repository == target.repository
            && newest.branch == target.branch
            && newest.scope_digest == target.scope_digest
    });
    let same_parent = newest.clone().filter(|newest| newest.parent == target.parent);
    let any_parent = newest.filter(|newest| newest.parent != target.parent);
    let chosen = same_parent.chain(any_parent).next()?;
    state.graphs.iter().find(|graph| {
        graph.state == StoreState::Published && graph.identity.as_deref() == Some(chosen.identity.as_str())
    })
}
