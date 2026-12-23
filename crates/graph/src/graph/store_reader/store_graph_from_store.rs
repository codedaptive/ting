use std::sync::Arc;

use ::store::Store;

use super::store_graph::StoreGraph;

impl StoreGraph {
    pub fn from_store(store: Store) -> StoreGraph {
        StoreGraph::from_stores(Arc::new(store), Vec::new())
    }
}
