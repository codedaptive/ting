use ::store::Store;

use super::store_graph::StoreGraph;

impl StoreGraph {
    pub fn from_store(store: Store) -> StoreGraph {
        StoreGraph::from_stores(store, Vec::new())
    }
}
