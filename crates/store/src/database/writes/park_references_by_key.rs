use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::layered::ReferenceWrites;
use crate::database::keys::{HideCauses, ReferenceKey};
use crate::database::writes::parked_values::parked_values;
use crate::database::writes::reference_key_rows::reference_key_rows;

impl Store {
    pub fn park_references_by_key(
        &self,
        keys: &[ReferenceKey],
        causes: &HideCauses<ReferenceKey>,
    ) -> Result<usize, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return ReferenceWrites::park_references_by_key(layer, keys, causes);
        }
        self.write_transaction(|rows| {
            let mut changed = 0;
            for key in keys {
                let values = parked_values(&key.reference_name, key.reference_kind);
                changed += rows
                    .update("unresolved_refs", values, &reference_key_rows(key))
                    .map_err(StoreError::Kit)?;
            }
            Ok(changed)
        })
    }
}
