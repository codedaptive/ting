use std::sync::PoisonError;

use persistence_kit::StorageError;

use crate::database::base::backend_error::backend_error;
use crate::database::base::change_counting_rows::ChangeCountingRows;
use crate::database::base::store_error::StoreError;

impl ChangeCountingRows<'_> {
    pub(super) fn hold(&self, error: StoreError) -> StorageError {
        if let StoreError::Kit(error) = error {
            return error;
        }
        let storage = backend_error(&error);
        *self.held.lock().unwrap_or_else(PoisonError::into_inner) = Some(error);
        storage
    }
}
