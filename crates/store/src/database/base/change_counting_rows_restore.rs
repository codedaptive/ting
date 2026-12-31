use std::sync::PoisonError;

use persistence_kit::StorageError;

use crate::database::base::change_counting_rows::ChangeCountingRows;
use crate::database::base::store_error::StoreError;

impl ChangeCountingRows<'_> {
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
}
