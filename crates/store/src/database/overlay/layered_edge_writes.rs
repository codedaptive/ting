use super::delete_merged_edges::delete_merged_edges;
use super::encode::encode;
use super::layered_store::LayeredStore;
use crate::database::base::store_error::StoreError;
use crate::database::keys::{EdgeKey, HideCauses};
use crate::database::layered::EdgeWrites;

impl EdgeWrites for LayeredStore {
    fn delete_edges_by_key(&self, keys: &[EdgeKey], causes: &HideCauses<EdgeKey>) -> Result<usize, StoreError> {
        self.write_patching_shadow(Default::default(), Default::default(), |rows, shadow| {
            delete_merged_edges(rows, &*self.base, shadow, keys, causes)
        })
    }

    fn max_edge_id(&self) -> Result<i64, StoreError> {
        Ok(encode(self.depth, self.overlay.max_edge_id()?))
    }
}
