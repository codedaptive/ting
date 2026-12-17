//! `StoreGraph::take_error`.

use ::store_kit::StoreError;

use super::store_graph::StoreGraph;

impl StoreGraph {
    /// The first store error a read met since the last call, if any, and forget it. A read that met an error
    /// returned its neutral result (see `StoreGraph`).
    pub fn take_error(&self) -> Option<StoreError> {
        match self.error.lock() {
            Ok(mut slot) => slot.take(),
            Err(poisoned) => poisoned.into_inner().take(),
        }
    }
}
