use std::sync::atomic::AtomicBool;
use std::collections::HashSet;

use ::shared::UnresolvedReference;

use super::copy_base_references::copy_base_references;
use super::key_complete_batches::key_complete_batches;
use super::layered_store::LayeredStore;
use super::parked_base_references::parked_base_references;
use super::visible_base_key_rows::visible_base_key_rows;
use crate::database::base::store_error::StoreError;
use crate::database::keys::ReferenceKey;
use crate::database::query::text_in_chunks::IN_CHUNK;

impl LayeredStore {
    pub(in crate::database) fn copy_parked_base_references(
        &self,
        wanted: impl Fn(&UnresolvedReference) -> bool,
        stop: Option<&AtomicBool>,
    ) -> Result<bool, StoreError> {
        let shadow = self.write_shadow()?;
        let parked = parked_base_references(&*self.base, &shadow)?;
        if shared::stop_requested(stop) {
            return Ok(true);
        }
        let mut keys = HashSet::new();
        let mut parked_ids = HashSet::new();
        for reference in parked.iter().filter(|r| wanted(r)) {
            keys.insert(ReferenceKey::from(reference));
            parked_ids.extend(reference.row_id);
        }
        if keys.is_empty() {
            return Ok(false);
        }
        let outcome = visible_base_key_rows(&*self.base, &shadow, &keys, stop)?;
        if outcome.stopped || outcome.value.is_empty() {
            return Ok(outcome.stopped);
        }
        drop(shadow);
        let mut copies = outcome.value;
        copies.sort_by_key(|reference| reference.row_id);
        if shared::stop_requested(stop) {
            return Ok(true);
        }
        let batches = key_complete_batches(&copies, IN_CHUNK);
        if shared::stop_requested(stop) {
            return Ok(true);
        }
        self.write_patching_shadow(Default::default(), Default::default(), |rows, _| {
            for batch in batches {
                if shared::stop_requested(stop) {
                    return Ok(true);
                }
                copy_base_references(rows, batch, |reference| {
                    reference.row_id.is_some_and(|id| parked_ids.contains(&id))
                })?;
            }
            Ok(false)
        })
    }
}
