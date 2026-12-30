use std::sync::atomic::AtomicBool;

use super::StopOutcome;
use ::shared::UnresolvedReference;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::layered::ReferenceWrites;
use crate::database::keys::{EdgeKey, HideCauses};
use crate::database::writes::delete_edge_rows_by_key::delete_edge_rows_by_key;
use crate::database::writes::reference_values::reference_values;

impl Store {
    pub fn replace_edges_by_key_with_references_with_stop(
        &self,
        edge_keys: &[EdgeKey],
        references: &[UnresolvedReference],
        causes: &HideCauses<EdgeKey>,
        stop: Option<&AtomicBool>,
    ) -> Result<StopOutcome<usize>, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return ReferenceWrites::replace_edges_by_key_with_references_with_stop(
                layer, edge_keys, references, causes, stop,
            );
        }
        if shared::stop_requested(stop) {
            return Ok(StopOutcome { value: 0, stopped: true });
        }
        self.write_transaction(|rows| {
            let removed = delete_edge_rows_by_key(rows, edge_keys)?;
            for reference in references {
                rows.insert("unresolved_refs", reference_values(reference)?)
                    .map_err(StoreError::Kit)?;
            }
            Ok(StopOutcome { value: removed, stopped: false })
        })
    }
}
