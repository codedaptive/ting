use ::shared::{Edge, UnresolvedReference};
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::writes::resolve_batch_report::ResolveBatchReport;

impl Store {
    pub fn persist_resolve_batch(
        &self,
        edges: &[Edge],
        resolved_row_ids: &[i64],
        failed: &[UnresolvedReference],
    ) -> Result<ResolveBatchReport, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return layer.layered_persist_resolve_batch(edges, resolved_row_ids, failed);
        }
        Ok(self.persist_resolve_batch_with_stop(edges, resolved_row_ids, failed, &|| false)?.value)
    }
}
