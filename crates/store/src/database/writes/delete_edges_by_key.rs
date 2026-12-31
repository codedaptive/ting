use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::layered::EdgeWrites;
use crate::database::keys::{EdgeKey, HideCauses};
use crate::database::writes::delete_edge_rows_by_key::delete_edge_rows_by_key;

impl Store {
    pub fn delete_edges_by_key(&self, keys: &[EdgeKey], causes: &HideCauses<EdgeKey>) -> Result<usize, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return EdgeWrites::delete_edges_by_key(layer, keys, causes);
        }
        self.write_transaction(|rows| delete_edge_rows_by_key(rows, keys))
    }
}
