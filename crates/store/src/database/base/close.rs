//! `Store::close`: close the index.

use std::sync::PoisonError;

use persistence_kit::Storage;

use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;

impl Store {
    pub fn close(self) -> Result<(), StoreError> {
        #[cfg(any(test, feature = "test-support"))]
        if crate::test_seams::close_fails_at(&self.path) {
            return Err(StoreError::Kit(persistence_kit::StorageError::BackendError {
                underlying: "test seam: Store::close fails".into(),
            }));
        }
        let _ = self.wal_heal.join();
        if let Some(layer) = self.layer {
            drop(self.connection);
            return layer.overlay.close();
        }
        self.connection
            .into_inner()
            .unwrap_or_else(PoisonError::into_inner)
            .storage
            .close()
            .map_err(StoreError::Kit)
    }
}
