use ::store::registry::RegistryState;
use ::watch_sync::WatchSyncError;

pub(super) fn parent_graph_commit<'a>(registry: &'a RegistryState, parent: &str) -> Result<&'a str, WatchSyncError> {
    registry
        .graphs
        .iter()
        .find(|graph| graph.identity.as_deref() == Some(parent))
        .map(|graph| graph.commit.as_str())
        .ok_or_else(|| WatchSyncError::Failed(format!("the graph registry records no parent graph {parent}")))
}
