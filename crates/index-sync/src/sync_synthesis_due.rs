use graph_api::{GraphError, ReferenceReads, SyncReads};

/// An overlay always needs synthesis. Otherwise check the flag and pending references.
pub fn sync_synthesis_due(store: &(impl ReferenceReads + SyncReads), overlay: bool) -> Result<bool, GraphError> {
    Ok(overlay || resolve_synthesis::synthesis_due(store)?)
}
