use ::shared::{Edge, UnresolvedReference};
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::keys::HideCauses;
use crate::database::writes::delete_reference_rows::delete_reference_rows;
use crate::database::writes::park_reference_rows::park_reference_rows;
use crate::database::writes::resolve_batch_report::ResolveBatchReport;
use crate::database::writes::store_batch::StoreBatch;
use crate::database::writes::write_rows::write_rows;

impl Store {
    pub fn persist_resolve_batch(
        &self,
        edges: &[Edge],
        resolved_row_ids: &[i64],
        failed: &[UnresolvedReference],
        causes: &HideCauses<i64>,
    ) -> Result<ResolveBatchReport, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return layer.layered_persist_resolve_batch(edges, resolved_row_ids, failed, causes);
        }
        self.write_transaction(|rows| {
            let written = write_rows(rows, &StoreBatch { edges, ..StoreBatch::default() })?;
            let deleted = delete_reference_rows(rows, resolved_row_ids)?;
            let parked = park_reference_rows(rows, failed)?;
            Ok(ResolveBatchReport { written, deleted, parked })
        })
    }
}
