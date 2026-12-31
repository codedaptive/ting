use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::overlay::layer_pending_references::LayerPendingReferences;
use crate::database::query::text_eq::text_eq;

impl Store {
    pub fn pending_references_by_layer(&self) -> Result<Vec<usize>, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return layer.layer_pending_references();
        }
        Ok(vec![self
            .rows()
            .count("unresolved_refs", Some(&text_eq("unresolved_refs", "status", "pending")))
            .map_err(StoreError::Kit)?])
    }
}
