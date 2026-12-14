//! Preserve the failure category when an operation crosses the graph interface.
use crate::StoreError;
use graph_data::GraphError;

impl From<StoreError> for GraphError {
    fn from(error: StoreError) -> Self {
        match error {
            StoreError::Graph(error) => error,
            StoreError::ReadOnly => Self::ReadOnly,
            StoreError::PinBySetMetadata => Self::ReservedPin,
            StoreError::StaleLayer { layer, pinned, base } => Self::StaleLayer { layer, pinned, base },
            StoreError::Unreadable { .. } => Self::Unreadable(error.to_string()),
            StoreError::Row(_) => Self::InvalidRow(error.to_string()),
            _ if error.is_lock_contention() => Self::Busy(error.to_string()),
            _ => Self::Backend(error.to_string()),
        }
    }
}

// Concrete operations can read through a graph base. Keep its diagnostics intact.
impl From<GraphError> for StoreError {
    fn from(error: GraphError) -> Self {
        match error {
            GraphError::ReadOnly => Self::ReadOnly,
            GraphError::ReservedPin => Self::PinBySetMetadata,
            GraphError::StaleLayer { layer, pinned, base } => Self::StaleLayer { layer, pinned, base },
            other => Self::Graph(other),
        }
    }
}
