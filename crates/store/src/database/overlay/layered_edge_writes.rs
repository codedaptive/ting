use super::delete_merged_edges::delete_merged_edges;
use super::encode::encode;
use super::layered_store::LayeredStore;
use crate::database::base::store_error::StoreError;
use crate::database::keys::EdgeKey;
use crate::database::layered::EdgeWrites;

impl EdgeWrites for LayeredStore {
    fn delete_edges_by_key(&self, keys: &[EdgeKey]) -> Result<usize, StoreError> {
        self.write_patching_shadow(Default::default(), Default::default(), |rows, shadow| {
            Ok(delete_merged_edges(rows, &*self.base, shadow, keys, None)?.value)
        })
    }

    /// The merged watermark: the overlay's own highest edge id as a layered id, `encode(depth, local)`. It is above
    /// every id the base hands out and below every overlay edge written later, so a rebind that counts the merged
    /// resolution edges up to it (`resolution_edges_by_target_name`) counts the edges one index's watermark counts
    /// (server spec rule 11). An overlay with no edges answers `encode(depth, 0)`.
    fn max_edge_id(&self) -> Result<i64, StoreError> {
        Ok(encode(self.depth, self.overlay.max_edge_id()?))
    }
}
