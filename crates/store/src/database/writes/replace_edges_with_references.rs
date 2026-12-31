use ::shared::UnresolvedReference;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::keys::HideCauses;

impl Store {
    pub fn replace_edges_with_references(
        &self,
        edge_ids: &[i64],
        references: &[UnresolvedReference],
        causes: &HideCauses<i64>,
    ) -> Result<usize, StoreError> {
        Ok(self.replace_edges_with_references_with_stop(edge_ids, references, causes, None)?.value)
    }
}
