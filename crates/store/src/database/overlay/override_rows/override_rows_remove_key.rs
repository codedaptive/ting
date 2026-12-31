use persistence_kit::RowStore;

use super::OverrideRows;
use crate::StoreError;

impl OverrideRows {
    pub(super) fn remove_key(&self, rows: &dyn RowStore) -> Result<u64, StoreError> {
        let predicate = if self.takes_synthesis { self.synthesis_is(false) } else { self.predicate(self.table) };
        Ok(u64::from(rows.delete(self.table, &predicate).map_err(StoreError::Kit)? != 0))
    }
}
