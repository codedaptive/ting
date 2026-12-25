use persistence_kit::RowStore;

use super::OverrideRows;
use crate::StoreError;

impl OverrideRows {
    pub(in crate::database::overlay) fn retarget(&self, rows: &dyn RowStore, to: Self) -> Result<u64, StoreError> {
        if self.key == to.key || self.remove_key(rows)? == 0 {
            return Ok(0);
        }
        let predicate = self.predicate(self.causes);
        let causes = rows.query_projected(self.causes, &["cause"], Some(&predicate), &[], None, None)
            .map_err(StoreError::Kit)?;
        for row in causes {
            to.add_cause(rows, row.values["cause"].clone())?;
        }
        rows.delete(self.causes, &predicate).map_err(StoreError::Kit)?;
        to.hide(rows)?;
        Ok(1)
    }
}
