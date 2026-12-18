use ::shared::UnresolvedReference;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;

impl Store {
    pub fn own_pending_references_after(
        &self,
        after: i64,
        limit: usize,
        prerequisites: Option<bool>,
    ) -> Result<Vec<UnresolvedReference>, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return layer.own_pending_references_after(after, limit, prerequisites);
        }
        self.pending_references_after(after, limit, prerequisites)
    }
}
