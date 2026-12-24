use persistence_kit::RowStore;

use super::OverrideRows;
use crate::StoreError;

impl OverrideRows {
    pub(in crate::database::overlay) fn remove(&self, rows: &dyn RowStore) -> Result<u64, StoreError> {
        rows.delete(self.causes, &self.predicate(self.causes)).map_err(StoreError::Kit)?;
        self.remove_key(rows)
    }
}
