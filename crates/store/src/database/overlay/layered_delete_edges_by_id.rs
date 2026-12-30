use super::layered_edge_keys::layered_edge_keys;
use super::layered_store::LayeredStore;
use crate::database::base::store_error::StoreError;
use crate::database::keys::HideCauses;
use crate::database::layered::EdgeWrites;

impl LayeredStore {
    pub(in crate::database) fn layered_delete_edges_by_id(
        &self,
        edge_ids: &[i64],
        causes: &HideCauses<i64>,
    ) -> Result<usize, StoreError> {
        let (keys, key_causes) = layered_edge_keys(self, &*self.write_shadow()?, edge_ids, causes)?;
        EdgeWrites::delete_edges_by_key(self, &keys, &key_causes)
    }
}
