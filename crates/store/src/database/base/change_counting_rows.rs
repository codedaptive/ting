use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

use persistence_kit::RowStore;

use crate::database::base::store_error::StoreError;
use crate::database::layered::FileReads;

pub(in crate::database) struct ChangeCountingRows<'a> {
    pub(in crate::database::base) inner: &'a dyn RowStore,
    pub(in crate::database::base) base: Option<&'a (dyn FileReads + Sync)>,
    changed: AtomicBool,
    pub(in crate::database::base) held: Mutex<Option<StoreError>>,
}

impl<'a> ChangeCountingRows<'a> {
    pub(in crate::database) fn new(rows: &'a dyn RowStore, base: Option<&'a (dyn FileReads + Sync)>) -> Self {
        Self {
            inner: rows,
            base,
            changed: AtomicBool::new(false),
            held: Mutex::new(None),
        }
    }

    pub(in crate::database) fn changed(&self) -> bool {
        self.changed.load(Ordering::Relaxed)
    }

    pub(in crate::database::base) fn note(&self, change: bool) {
        if change {
            self.changed.store(true, Ordering::Relaxed);
        }
    }
}
