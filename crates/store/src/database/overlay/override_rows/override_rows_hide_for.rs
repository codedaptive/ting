use persistence_kit::{RowStore, TypedValue};

use super::OverrideRows;
use crate::database::overlay::override_cause_text::OverrideCauseText;
use crate::layer_file::OverrideCause;
use crate::StoreError;

impl OverrideRows {
    pub(in crate::database::overlay) fn hide_for(self, rows: &dyn RowStore, cause: &OverrideCause) -> Result<bool, StoreError> {
        self.add_cause(rows, TypedValue::Text(OverrideCauseText::encode(cause)))?;
        self.hide(rows)
    }
}
