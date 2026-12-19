use super::count_hidden_pending_pages::count_hidden_pending_pages;
use super::layered_store::LayeredStore;
use super::shadowed_reads::ShadowedReads;
use crate::database::base::store_error::StoreError;

const PENDING_PAGE: usize = 1000;

impl LayeredStore {
    pub(in crate::database) fn hidden_pending_count(
        &self,
        shadow: &ShadowedReads,
        base_pending: usize,
    ) -> Result<usize, StoreError> {
        if base_pending == 0 {
            return Ok(0);
        }
        count_hidden_pending_pages(
            PENDING_PAGE,
            |after, limit| self.base.pending_references_after(after, limit, None),
            |reference| shadow.hides_reference(reference),
        )
    }
}
