use super::edge_writes::EdgeWrites;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::keys::{EdgeKey, HideCauses};

impl EdgeWrites for Store {
    fn delete_edges_by_key(&self, keys: &[EdgeKey], causes: &HideCauses<EdgeKey>) -> Result<usize, StoreError> {
        Store::delete_edges_by_key(self, keys, causes)
    }

    fn max_edge_id(&self) -> Result<i64, StoreError> {
        Store::max_edge_id(self)
    }
}
