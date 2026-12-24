use std::sync::PoisonError;

use super::layered_store::LayeredStore;
use super::write_merged_rows::write_merged_rows;
use crate::database::base::read_identity::read_identity;
use crate::database::base::store_error::StoreError;
use crate::database::base::write_identity_record::write_identity_record;
use crate::database::index_state::record_finished_job::record_finished_job;
use crate::database::index_state::LayerOrigin;
use crate::database::writes::batch_report::BatchReport;
use crate::database::writes::check_removed_metadata::check_removed_metadata;
use crate::database::writes::delete_metadata::delete_metadata;
use crate::database::writes::store_batch::StoreBatch;
use crate::database::writes::upsert_metadata::upsert_metadata;
use crate::identity::IdentityRecord;

impl LayeredStore {
    pub fn finish_index_job_recording(
        &self,
        batch: &StoreBatch,
        metadata: &[(&str, &str)],
        removed: &[&str],
        record: &IdentityRecord,
        updated_at: i64,
    ) -> Result<(BatchReport, u64), StoreError> {
        check_removed_metadata(metadata, removed)?;
        let mut shadow = self.write_shadow()?;
        let (written, recorded) = self.layer_transaction(|rows| {
            write_identity_record(rows, self.overlay.path(), record)?;
            let report = write_merged_rows(rows, &*self.base, &mut shadow, batch)?;
            for (key, value) in metadata {
                upsert_metadata(rows, key, value, updated_at)?;
            }
            for key in removed {
                delete_metadata(rows, key)?;
            }
            let finished = record_finished_job(rows, updated_at)?;
            Ok(((report, finished), read_identity(rows, self.overlay.path())?))
        })?;
        let mut origin = self.overlay.origin.lock().unwrap_or_else(PoisonError::into_inner);
        *origin = LayerOrigin::recorded(recorded.as_ref(), origin.take());
        Ok(written)
    }
}
