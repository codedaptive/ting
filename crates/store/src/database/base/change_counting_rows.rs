use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, PoisonError};

use persistence_kit::{RowStore, StorageError};

use crate::database::base::store_error::StoreError;
use crate::database::layered::FileReads;

pub(in crate::database) struct ChangeCountingRows<'a> {
    pub(in crate::database::base) inner: &'a dyn RowStore,
    pub(in crate::database::base) base: Option<&'a (dyn FileReads + Sync)>,
    changed: AtomicBool,
    held: Mutex<Option<StoreError>>,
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

    pub(super) fn hold(&self, error: StoreError) -> StorageError {
        if let StoreError::Kit(error) = error {
            return error;
        }
        let underlying = error.to_string();
        *self.held.lock().unwrap_or_else(PoisonError::into_inner) = Some(error);
        StorageError::BackendError { underlying }
    }

    pub(super) fn restore(&self, error: StoreError) -> StoreError {
        let StoreError::Kit(StorageError::BackendError { underlying }) = &error else {
            return error;
        };
        self.held
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take_if(|held| held.to_string() == *underlying)
            .unwrap_or(error)
    }

    pub(in crate::database::base) fn note(&self, change: bool) {
        if change {
            self.changed.store(true, Ordering::Relaxed);
        }
    }
}
