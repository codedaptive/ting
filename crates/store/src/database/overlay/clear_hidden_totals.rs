use persistence_kit::{RowStore, StoragePredicate};

use crate::StoreError;

pub(super) fn clear_hidden_totals(rows: &dyn RowStore) -> Result<(), StoreError> {
    rows.delete("hidden_totals", &StoragePredicate::IsTrue).map_err(StoreError::Kit)?;
    Ok(())
}
