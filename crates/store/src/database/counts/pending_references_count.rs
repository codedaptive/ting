use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::layered::CountReads;
use crate::database::query::text_eq::text_eq;

impl Store {
    pub fn pending_references_count(&self) -> Result<usize, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return CountReads::pending_references_count(layer);
        }
        self.rows()
            .count("unresolved_refs", Some(&text_eq("unresolved_refs", "status", "pending")))
            .map_err(StoreError::Kit)
    }
}
