use std::collections::BTreeSet;

use persistence_kit::{RowStore, TypedValue};

use super::OverrideRows;
use crate::database::overlay::override_cause_text::OverrideCauseText;
use crate::layer_file::OverrideCause;
use crate::StoreError;

impl OverrideRows {
    pub(in crate::database::overlay) fn replace(self, rows: &dyn RowStore, causes: &BTreeSet<OverrideCause>) -> Result<(), StoreError> {
        if causes.is_empty() {
            self.remove(rows)?;
            return Ok(());
        }
        rows.delete(self.causes, &self.predicate(self.causes)).map_err(StoreError::Kit)?;
        for cause in causes {
            self.add_cause(rows, TypedValue::Text(OverrideCauseText::encode(cause)))?;
        }
        self.hide(rows)?;
        Ok(())
    }
}
