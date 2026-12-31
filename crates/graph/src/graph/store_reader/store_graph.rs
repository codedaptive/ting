use std::sync::atomic::AtomicUsize;
use std::sync::{Arc, Mutex};

use ::store::Store;
use ::store::StoreError;

pub struct StoreGraph {
    pub(super) readers: Vec<Arc<Store>>,
    pub(super) next: AtomicUsize,
    pub(super) error: Mutex<Option<StoreError>>,
}
