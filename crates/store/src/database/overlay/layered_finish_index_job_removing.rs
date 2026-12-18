use super::layered_store::LayeredStore;
use super::write_merged_rows::write_merged_rows;
use crate::database::base::store_error::StoreError;
use crate::database::index_state::record_finished_job::record_finished_job;
use crate::database::writes::batch_report::BatchReport;
use crate::database::writes::check_removed_metadata::check_removed_metadata;
use crate::database::writes::delete_metadata::delete_metadata;
use crate::database::writes::store_batch::StoreBatch;
use crate::database::writes::upsert_metadata::upsert_metadata;

impl LayeredStore {
    pub fn finish_index_job_removing(
        &self,
        batch: &StoreBatch,
        metadata: &[(&str, &str)],
        removed: &[&str],
        updated_at: i64,
    ) -> Result<(BatchReport, u64), StoreError> {
        check_removed_metadata(metadata, removed)?;
        let mut shadow = self.write_shadow()?;
        self.overlay.write_transaction(|rows| {
            let report = write_merged_rows(rows, &*self.base, &mut shadow, batch)?;
            for (key, value) in metadata {
                upsert_metadata(rows, key, value, updated_at)?;
            }
            for key in removed {
                delete_metadata(rows, key)?;
            }
            Ok((report, record_finished_job(rows, updated_at)?))
        })
    }
}
