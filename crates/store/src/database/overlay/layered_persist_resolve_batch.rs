use ::shared::{Edge, UnresolvedReference};

use super::layered_store::LayeredStore;
use super::overlay_reference_ids::overlay_reference_ids;
use super::overlay_references::overlay_references;
use super::write_merged_rows::write_merged_rows;
use crate::database::base::store_error::StoreError;
use crate::database::keys::HideCauses;
use crate::database::writes::delete_reference_rows::delete_reference_rows;
use crate::database::writes::park_reference_rows::park_reference_rows;
use crate::database::writes::resolve_batch_report::ResolveBatchReport;
use crate::database::writes::store_batch::StoreBatch;

impl LayeredStore {
    pub(in crate::database) fn layered_persist_resolve_batch(
        &self,
        edges: &[Edge],
        resolved_row_ids: &[i64],
        failed: &[UnresolvedReference],
        causes: &HideCauses<i64>,
    ) -> Result<ResolveBatchReport, StoreError> {
        self.write_patching_shadow_exact(Default::default(), Default::default(), |rows, shadow| {
            let ids: Vec<i64> =
                resolved_row_ids.iter().copied().chain(failed.iter().filter_map(|reference| reference.row_id)).collect();
            let (locals, copies) = overlay_reference_ids(self, rows, shadow, &ids, causes)?;
            let written = write_merged_rows(rows, &*self.base, shadow, &StoreBatch { edges, ..StoreBatch::default() })?;
            let resolved: Vec<i64> = resolved_row_ids.iter().filter_map(|id| locals.get(id).copied()).collect();
            let deleted = delete_reference_rows(rows, &resolved)?;
            let parked = park_reference_rows(rows, &overlay_references(failed, &locals))?;
            Ok((ResolveBatchReport { written, deleted, parked }, (resolved, Some(copies))))
        })
    }
}
