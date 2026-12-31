use persistence_kit::RowStore;

use super::layered_store::LayeredStore;
use crate::StoreError;

impl LayeredStore {
    pub(super) fn layer_transaction<T>(
        &self,
        work: impl FnOnce(&dyn RowStore) -> Result<T, StoreError>,
    ) -> Result<T, StoreError> {
        self.layer_transaction_touching(work).map(|(value, _)| value)
    }
}
