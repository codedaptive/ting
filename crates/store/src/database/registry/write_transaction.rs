use persistence_kit::{RowStore, Storage};

use super::next_id::next_id;
use crate::database::base::in_transaction::in_transaction;
use crate::StoreError;

pub(super) fn write_transaction<T>(
    storage: &dyn Storage,
    before: impl FnOnce() -> Result<(), StoreError>,
    work: impl FnOnce(&dyn RowStore) -> Result<T, StoreError>,
    on_failed_commit: impl FnOnce(),
) -> Result<T, StoreError> {
    in_transaction(
        storage,
        || {
            before()?;
            let rows = storage.row_store();
            next_id(rows.as_ref(), "revision")?;
            work(rows.as_ref())
        },
        on_failed_commit,
    )
}
