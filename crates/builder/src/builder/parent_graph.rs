use ::store::registry::{GraphRecord, RegistryState};
use ::watch_sync::WatchSyncError;

pub(super) fn parent_graph<'a>(registry: &'a RegistryState, parent: &str) -> Result<&'a GraphRecord, WatchSyncError> {
    registry
        .graphs
        .iter()
        .find(|graph| graph.identity.as_deref() == Some(parent))
        .ok_or_else(|| WatchSyncError::Failed(format!("the graph registry records no parent graph {parent}")))
}
