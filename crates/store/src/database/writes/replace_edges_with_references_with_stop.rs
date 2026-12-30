use std::sync::atomic::AtomicBool;

use super::StopOutcome;
use ::shared::UnresolvedReference;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::keys::HideCauses;
use crate::database::writes::delete_edge_rows::delete_edge_rows;
use crate::database::writes::reference_values::reference_values;

impl Store {
    pub fn replace_edges_with_references_with_stop(
        &self,
        edge_ids: &[i64],
        references: &[UnresolvedReference],
        causes: &HideCauses<i64>,
        stop: Option<&AtomicBool>,
    ) -> Result<StopOutcome<usize>, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return layer.layered_replace_edges_with_references(edge_ids, references, causes, stop);
        }
        if shared::stop_requested(stop) {
            return Ok(StopOutcome { value: 0, stopped: true });
        }
        self.write_transaction(|rows| {
            let removed = delete_edge_rows(rows, edge_ids)?;
            for reference in references {
                rows.insert("unresolved_refs", reference_values(reference)?)
                    .map_err(StoreError::Kit)?;
            }
            Ok(StopOutcome { value: removed, stopped: false })
        })
    }
}
