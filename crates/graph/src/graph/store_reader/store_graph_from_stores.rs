use std::sync::atomic::AtomicUsize;
use std::sync::{Arc, Mutex};

use ::store::Store;

use super::store_graph::StoreGraph;

impl StoreGraph {
    pub fn from_stores(first: Arc<Store>, rest: Vec<Arc<Store>>) -> StoreGraph {
        StoreGraph {
            readers: std::iter::once(first).chain(rest).collect(),
            next: AtomicUsize::new(0),
            error: Mutex::new(None),
        }
    }
}
