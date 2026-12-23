use std::sync::atomic::AtomicBool;

use ::shared::UnresolvedReference;

use super::delete_merged_edges::delete_merged_edges;
use super::layered_store::LayeredStore;
use crate::database::base::store_error::StoreError;
use crate::database::keys::EdgeKey;
use crate::database::writes::with_stop_rollback::with_stop_rollback;
use crate::database::writes::reference_values::reference_values;
use crate::database::writes::StopOutcome;

impl LayeredStore {
    pub(in crate::database) fn layered_replace_edges_by_key_with_references(
        &self,
        edge_keys: &[EdgeKey],
        references: &[UnresolvedReference],
        stop: Option<&AtomicBool>,
    ) -> Result<StopOutcome<usize>, StoreError> {
        with_stop_rollback(|rollback| {
            self.write_patching_shadow(Default::default(), Default::default(), |rows, shadow| {
                let removed = delete_merged_edges(rows, &*self.base, shadow, edge_keys, stop)?;
                if removed.stopped {
                    return Err(rollback());
                }
                for reference in references {
                    rows.insert("unresolved_refs", reference_values(reference)?).map_err(StoreError::Kit)?;
                }
                Ok(removed.value)
            })
        })
    }
}
