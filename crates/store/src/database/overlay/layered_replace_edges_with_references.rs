use std::sync::atomic::AtomicBool;
use ::shared::UnresolvedReference;

use super::layered_edge_keys::layered_edge_keys;
use super::layered_store::LayeredStore;
use crate::database::base::store_error::StoreError;
use crate::database::keys::HideCauses;
use crate::database::layered::ReferenceWrites;
use crate::database::writes::StopOutcome;

impl LayeredStore {
    pub(in crate::database) fn layered_replace_edges_with_references(
        &self,
        edge_ids: &[i64],
        references: &[UnresolvedReference],
        causes: &HideCauses<i64>,
        stop: Option<&AtomicBool>,
    ) -> Result<StopOutcome<usize>, StoreError> {
        if shared::stop_requested(stop) {
            return Ok(StopOutcome { value: 0, stopped: true });
        }
        let (keys, key_causes) = layered_edge_keys(self, &*self.write_shadow()?, edge_ids, causes)?;
        if shared::stop_requested(stop) {
            return Ok(StopOutcome { value: 0, stopped: true });
        }
        ReferenceWrites::replace_edges_by_key_with_references_with_stop(self, &keys, references, &key_causes, stop)
    }
}
