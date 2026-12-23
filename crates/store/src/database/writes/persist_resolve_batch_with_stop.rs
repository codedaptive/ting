use ::shared::{Edge, UnresolvedReference};
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::writes::delete_reference_rows::delete_reference_rows;
use crate::database::writes::park_reference_rows::park_reference_rows;
use crate::database::writes::resolve_batch_report::ResolveBatchReport;
use crate::database::writes::store_batch::StoreBatch;
use crate::database::writes::with_stop_rollback::with_stop_rollback;
use crate::database::writes::StopOutcome;
use crate::database::writes::write_rows::write_rows;

impl Store {
    pub fn persist_resolve_batch_with_stop(
        &self,
        edges: &[Edge],
        resolved_row_ids: &[i64],
        failed: &[UnresolvedReference],
        stop: &dyn Fn() -> bool,
    ) -> Result<StopOutcome<ResolveBatchReport>, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return layer.persist_resolve_batch_with_stop(edges, resolved_row_ids, failed, stop);
        }
        if stop() {
            return Ok(StopOutcome { value: ResolveBatchReport::default(), stopped: true });
        }
        with_stop_rollback(|rollback| {
            self.write_transaction(|rows| {
                let written = write_rows(rows, &StoreBatch { edges, ..StoreBatch::default() })?;
                if stop() {
                    return Err(rollback());
                }
                let deleted = delete_reference_rows(rows, resolved_row_ids)?;
                if stop() {
                    return Err(rollback());
                }
                let parked = park_reference_rows(rows, failed)?;
                Ok(ResolveBatchReport { written, deleted, parked })
            })
        })
    }
}
