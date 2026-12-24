use persistence_kit::RowStore;

use super::OverrideRows;
use crate::database::overlay::insert_or_ignore::insert_or_ignore;
use crate::StoreError;

impl OverrideRows {
    pub(in crate::database::overlay) fn hide(self, rows: &dyn RowStore) -> Result<bool, StoreError> {
        insert_or_ignore(rows, self.table, self.key)
    }
}
