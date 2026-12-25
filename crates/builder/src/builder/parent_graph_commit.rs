use super::parent_graph::parent_graph;
use ::store::registry::RegistryState;
use ::watch_sync::WatchSyncError;

pub(super) fn parent_graph_commit<'a>(registry: &'a RegistryState, parent: &str) -> Result<&'a str, WatchSyncError> {
    parent_graph(registry, parent).map(|graph| graph.commit.as_str())
}
