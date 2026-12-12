use std::sync::atomic::AtomicUsize;
use std::sync::Mutex;

use ::store::Store;
use ::store::StoreError;

pub struct StoreGraph {
    pub(super) readers: Vec<Store>,
    pub(super) next: AtomicUsize,
    pub(super) error: Mutex<Option<StoreError>>,
}
