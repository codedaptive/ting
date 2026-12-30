use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::keys::HideCauses;
use crate::database::writes::delete_reference_rows::delete_reference_rows;

impl Store {
    pub fn delete_references_by_row_id(&self, row_ids: &[i64], causes: &HideCauses<i64>) -> Result<usize, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return layer.layered_delete_references_by_row_id(row_ids, causes);
        }
        self.write_transaction(|rows| delete_reference_rows(rows, row_ids))
    }
}
