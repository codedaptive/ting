use std::sync::atomic::Ordering;

use ::store::Store;

use super::store_graph::StoreGraph;

impl StoreGraph {
    pub fn store(&self) -> &Store {
        &self.readers[self.next.fetch_add(1, Ordering::Relaxed) % self.readers.len()]
    }
}
