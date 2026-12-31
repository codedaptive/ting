use ::shared::{Edge, UnresolvedReference};
use crate::database::base::store_error::StoreError;
use crate::database::overlay::layered_row_ids::LayeredRowIds;
use super::shared_reader::SharedReader;

impl LayeredRowIds for SharedReader {
    fn edges_out_of_with_ids(&self, sources: &[&str]) -> Result<Vec<(i64, Edge)>, StoreError> {
        self.pick().edges_out_of_with_ids(sources)
    }

    fn edges_into_with_ids(&self, targets: &[&str]) -> Result<Vec<(i64, Edge)>, StoreError> {
        self.pick().edges_into_with_ids(targets)
    }

    fn edge_by_row_id(&self, id: i64) -> Result<Option<Edge>, StoreError> {
        self.pick().edge_by_row_id(id)
    }

    fn reference_by_row_id(&self, id: i64) -> Result<Option<UnresolvedReference>, StoreError> {
        self.pick().reference_by_row_id(id)
    }

    fn references_by_row_ids(&self, ids: &[i64]) -> Result<Vec<UnresolvedReference>, StoreError> {
        self.pick().references_by_row_ids(ids)
    }

    fn node_row_ids(&self, ids: &[&str]) -> Result<Vec<(i64, String)>, StoreError> {
        self.pick().node_row_ids(ids)
    }

    fn node_targets_by_names(&self, names: &[&str]) -> Result<Vec<(i64, String, String)>, StoreError> {
        self.pick().node_targets_by_names(names)
    }
}
