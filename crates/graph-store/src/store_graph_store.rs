//! `StoreGraph::store`.

use ::store_handle::Store;

use super::store_graph::StoreGraph;

impl StoreGraph {
    /// The store the graph reads through, for the store reads `GraphReader` has no method for (counts by kind and
    /// language, file records, metadata). Its errors come back from each call, not through `take_error`.
    pub fn store(&self) -> &Store {
        &self.store
    }
}
