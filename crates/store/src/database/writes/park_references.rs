use ::shared::UnresolvedReference;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::keys::HideCauses;
use crate::database::writes::park_reference_rows::park_reference_rows;

impl Store {
    pub fn park_references(&self, references: &[UnresolvedReference], causes: &HideCauses<i64>) -> Result<usize, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return layer.layered_park_references(references, causes);
        }
        self.write_transaction(|rows| park_reference_rows(rows, references))
    }
}
