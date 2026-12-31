use persistence_kit::RowStore;

use super::{Store, StoreError};

impl Store {
    pub(in crate::database) fn write_transaction<T>(
        &self,
        work: impl FnOnce(&dyn RowStore) -> Result<T, StoreError>,
    ) -> Result<T, StoreError> {
        self.write_transaction_settled(None, work, |_, _, _| Ok(()))
    }
}
