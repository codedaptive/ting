use persistence_kit::RowStore;

use super::OverrideRows;
use crate::StoreError;

impl OverrideRows {
    pub(super) fn remove_key(&self, rows: &dyn RowStore) -> Result<u64, StoreError> {
        Ok(u64::from(rows.delete(self.table, &self.predicate(self.table)).map_err(StoreError::Kit)? != 0))
    }
}
