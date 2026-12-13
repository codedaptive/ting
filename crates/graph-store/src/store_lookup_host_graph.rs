//! `StoreLookupHost::graph`.

use super::store_graph::StoreGraph;
use super::store_lookup_host::StoreLookupHost;

impl StoreLookupHost {
    /// The graph reader the host reads names and files through, for the graph algorithms and its `take_error`.
    pub fn graph(&self) -> &StoreGraph {
        &self.graph
    }
}
