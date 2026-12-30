use persistence_kit::RowStore;

use super::OverrideRows;
use crate::database::overlay::override_cause_text::OverrideCauseText;
use crate::database::query::text_in_chunks::text_in_chunks;
use crate::layer_file::OverrideCause;
use crate::StoreError;

impl OverrideRows {
    pub(in crate::database::overlay) fn drop_causes(rows: &dyn RowStore, removed: &[OverrideCause]) -> Result<u64, StoreError> {
        let encoded: Vec<_> = removed.iter().map(OverrideCauseText::encode).collect();
        let names: Vec<_> = encoded.iter().map(String::as_str).collect();
        let mut count = 0;
        for (table, causes, takes_synthesis) in [
            ("edge_overrides", "edge_override_causes", true),
            ("reference_overrides", "reference_override_causes", false),
        ] {
            for predicate in text_in_chunks(causes, "cause", &names) {
                let affected = rows.query(causes, Some(&predicate), &[], None, None).map_err(StoreError::Kit)?;
                rows.delete(causes, &predicate).map_err(StoreError::Kit)?;
                for mut row in affected {
                    row.values.remove("cause");
                    let entry = Self { table, causes, takes_synthesis, key: row.values };
                    if rows.count(causes, Some(&entry.predicate(causes))).map_err(StoreError::Kit)? == 0 {
                        count += entry.remove_key(rows)?;
                    }
                }
            }
        }
        Ok(count)
    }
}
