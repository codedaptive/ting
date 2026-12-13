//! Convert database failures at the graph boundary.
use graph_data::GraphError;
use store_kit::StoreError;

/// Preserve actionable store failures and the diagnostic text of other failures.
pub fn graph_error(error: StoreError) -> GraphError {
    match error {
        StoreError::ReadOnly => GraphError::ReadOnly,
        StoreError::PinBySetMetadata => GraphError::ReservedPin,
        StoreError::StaleLayer { layer, pinned, base } => {
            GraphError::StaleLayer { layer: layer.path().into(), pinned, base }
        }
        StoreError::Unreadable { .. } => GraphError::Unreadable(error.to_string()),
        StoreError::Row(_) => GraphError::InvalidRow(error.to_string()),
        _ if error.is_busy() => GraphError::Busy(error.to_string()),
        _ => GraphError::Backend(error.to_string()),
    }
}
