use ::shared::UnresolvedReference;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::keys::{EdgeKey, HideCauses};

impl Store {
    pub fn replace_edges_by_key_with_references(
        &self,
        edge_keys: &[EdgeKey],
        references: &[UnresolvedReference],
        causes: &HideCauses<EdgeKey>,
    ) -> Result<usize, StoreError> {
        Ok(self.replace_edges_by_key_with_references_with_stop(edge_keys, references, causes, None)?.value)
    }
}
