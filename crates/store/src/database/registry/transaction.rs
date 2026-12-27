use persistence_kit::RowStore;

use super::write_transaction::write_transaction;
use super::Registry;
use crate::StoreError;

impl Registry {
    pub(super) fn transaction<T>(
        &self,
        work: impl FnOnce(&dyn RowStore) -> Result<T, StoreError>,
    ) -> Result<T, StoreError> {
        self.with_storage(|storage, failed_commit| {
            write_transaction(storage, || Ok(()), work, || *failed_commit = true)
        })
    }
}
