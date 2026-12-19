use std::collections::HashSet;

use super::layered_store::LayeredStore;
use crate::database::base::store_error::StoreError;
use crate::database::query::projected::projected;
use crate::database::query::text_column::text_column;
use crate::database::query::text_in_chunks::text_in_chunks;

impl LayeredStore {
    pub(super) fn layered_last_indexed_at(&self) -> Result<Option<i64>, StoreError> {
        self.require_current_pin()?;
        let overlay = self.overlay.last_indexed_at()?;
        let rows = self.overlay.rows();
        let base = self.base.latest_indexed_at_excluding(&|paths| {
            let mut held = HashSet::new();
            for table in ["files", "path_tombstones"] {
                for chunk in text_in_chunks(table, "path", paths) {
                    for row in projected(rows.as_ref(), table, &["path"], &chunk)? {
                        held.insert(text_column(&row, "path")?.to_owned());
                    }
                }
            }
            Ok(held)
        })?;
        Ok(overlay.max(base))
    }
}
