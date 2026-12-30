use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::keys::HideCauses;
use crate::database::writes::delete_edge_rows::delete_edge_rows;

impl Store {
    pub fn delete_edges_by_id(&self, edge_ids: &[i64], causes: &HideCauses<i64>) -> Result<usize, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return layer.layered_delete_edges_by_id(edge_ids, causes);
        }
        self.write_transaction(|rows| delete_edge_rows(rows, edge_ids))
    }
}
