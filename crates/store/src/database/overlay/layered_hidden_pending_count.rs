use super::layered_store::LayeredStore;
use super::shadowed_reads::ShadowedReads;
use crate::database::base::store_error::StoreError;

impl LayeredStore {
    pub(in crate::database) fn hidden_pending_count(
        &self,
        shadow: &ShadowedReads,
        base_pending: usize,
    ) -> Result<usize, StoreError> {
        if base_pending == 0 {
            return Ok(0);
        }
        self.base.pending_count_hidden(&shadow.node_ids, &shadow.reference_overrides)
    }
}
