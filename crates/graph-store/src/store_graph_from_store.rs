//! `StoreGraph::from_store`.

use std::sync::Mutex;

use ::store_handle::Store;

use super::store_graph::StoreGraph;

impl StoreGraph {
    /// The graph over `store`, already open: a reader (`Store::open_reader`), or an overlay's handle
    /// (`LayeredStore::into_store`), whose reads answer the overlay's merged view over its base. No read error is kept
    /// yet.
    pub fn from_store(store: Store) -> StoreGraph {
        StoreGraph {
            store,
            error: Mutex::new(None),
        }
    }
}
