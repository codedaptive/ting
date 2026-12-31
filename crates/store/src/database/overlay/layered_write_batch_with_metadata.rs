use super::layered_file_writes::batch_changes;
use super::layered_store::LayeredStore;
use super::write_base_epoch::write_base_epoch;
use super::write_merged_rows::write_merged_rows;
use crate::database::base::store_error::StoreError;
use crate::database::writes::batch_report::BatchReport;
use crate::database::writes::store_batch::StoreBatch;
use crate::database::writes::upsert_metadata::upsert_metadata;
use crate::schema::BASE_CONTENT_REVISION_KEY;

impl LayeredStore {
    pub fn write_batch_with_metadata(
        &self,
        batch: &StoreBatch,
        metadata: &[(&str, &str)],
        updated_at: i64,
    ) -> Result<BatchReport, StoreError> {
        let (touched, ids) = batch_changes(batch);
        self.write_patching_shadow(touched, ids, |rows, shadow| {
            let report = write_merged_rows(rows, &*self.base, shadow, batch)?;
            for (key, value) in metadata {
                upsert_metadata(rows, key, value, updated_at)?;
            }
            if metadata.iter().any(|(key, _)| *key == BASE_CONTENT_REVISION_KEY) {
                write_base_epoch(rows, &*self.base, updated_at)?;
            }
            Ok(report)
        })
    }
}
