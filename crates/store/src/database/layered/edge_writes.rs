use crate::database::base::store_error::StoreError;
use crate::database::keys::{EdgeKey, HideCauses};

pub trait EdgeWrites {
    fn delete_edges_by_key(&self, keys: &[EdgeKey], causes: &HideCauses<EdgeKey>) -> Result<usize, StoreError>;

    fn max_edge_id(&self) -> Result<i64, StoreError>;
}
