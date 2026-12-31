use persistence_kit::{RowStore, TypedValue};

use super::OverrideRows;
use crate::database::overlay::insert_or_ignore::insert_or_ignore;
use crate::StoreError;

impl OverrideRows {
    pub(super) fn add_cause(&self, rows: &dyn RowStore, cause: TypedValue) -> Result<(), StoreError> {
        let mut values = self.key.clone();
        values.insert("cause".into(), cause);
        insert_or_ignore(rows, self.causes, values)?;
        Ok(())
    }
}
