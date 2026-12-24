use persistence_kit::{RowStore, Storage};

use super::next_id::next_id;
use super::Registry;
use crate::database::base::in_transaction::in_transaction;
use crate::StoreError;

impl Registry {
    pub(super) fn transaction<T>(
        &self,
        work: impl FnOnce(&dyn RowStore) -> Result<T, StoreError>,
    ) -> Result<T, StoreError> {
        self.with_storage(|storage, failed_commit| {
            in_transaction(
                storage,
                || {
                    let rows = storage.row_store();
                    next_id(rows.as_ref(), "revision")?;
                    work(rows.as_ref())
                },
                || *failed_commit = true,
            )
        })
    }
}
