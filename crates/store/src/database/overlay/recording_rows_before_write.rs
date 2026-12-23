use std::collections::BTreeMap;

use persistence_kit::{StoragePredicate, StorageResult, TypedValue};

use super::recording_rows::RecordingRows;

impl RecordingRows<'_> {
    pub(super) fn before_write(
        &self,
        table: &str,
        values: Option<&BTreeMap<String, TypedValue>>,
        predicate: Option<&StoragePredicate>,
    ) -> StorageResult<()> {
        self.written.lock().unwrap_or_else(|e| e.into_inner()).record(self.inner, table, values, predicate)?;
        self.record(table, values, predicate)
    }
}
