use ::shared::UnresolvedReference;

use super::layered_store::LayeredStore;
use crate::database::base::store_error::StoreError;

impl LayeredStore {
    pub(in crate::database) fn own_pending_references_after(
        &self,
        after: i64,
        limit: usize,
        prerequisites: Option<bool>,
    ) -> Result<Vec<UnresolvedReference>, StoreError> {
        let shadow = self.shadowed_reads()?;
        self.layered_pending(
            &shadow,
            |after, upper, limit| self.pending_in_place(&shadow, after, upper, limit, prerequisites, |_| true),
            after,
            limit,
            |_, _| Ok(Vec::new()),
            |after, limit| self.overlay.pending_references_after(after, limit, prerequisites),
        )
    }
}
