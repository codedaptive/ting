use std::collections::BTreeMap;

use persistence_kit::{StoragePredicate, StorageResult, TypedValue};

use super::hidden_region::HiddenRegion;
use super::recording_rows::RecordingRows;

impl<'a> RecordingRows<'a> {
    pub(super) fn record(
        &self,
        table: &str,
        values: Option<&BTreeMap<String, TypedValue>>,
        predicate: Option<&StoragePredicate>,
    ) -> StorageResult<()> {
        {
            let mut tables = self.tables.lock().unwrap_or_else(|e| e.into_inner());
            if !tables.contains(table) {
                tables.insert(table.to_owned());
            }
        }
        let Some(region) = &self.region else { return Ok(()) };
        let columns = HiddenRegion::columns(table);
        if columns.is_empty() {
            return Ok(());
        }
        let mut region = region.lock().unwrap_or_else(|e| e.into_inner());
        if region.gave_up {
            return Ok(());
        }
        if values.is_none() && matches!(predicate, Some(StoragePredicate::IsTrue)) {
            region.gave_up = true;
            return Ok(());
        }
        if predicate.is_some() {
            for mut row in self.inner.query_projected(table, columns, predicate, &[], None, None)? {
                region.snapshot(self.inner, table, &row.values)?;
                if let Some(changes) = values {
                    row.values.extend(changes.clone());
                    region.snapshot(self.inner, table, &row.values)?;
                }
            }
        } else if let Some(values) = values {
            region.snapshot(self.inner, table, values)?;
        }
        Ok(())
    }
}
