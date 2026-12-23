use ::shared::{Edge, UnresolvedReference};

use super::layered_store::LayeredStore;
use crate::database::base::store_error::StoreError;
use crate::database::writes::resolve_batch_report::ResolveBatchReport;

impl LayeredStore {
    pub(in crate::database) fn layered_persist_resolve_batch(
        &self,
        edges: &[Edge],
        resolved_row_ids: &[i64],
        failed: &[UnresolvedReference],
    ) -> Result<ResolveBatchReport, StoreError> {
        Ok(self.persist_resolve_batch_with_stop(edges, resolved_row_ids, failed, &|| false)?.value)
    }
}
