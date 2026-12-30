use std::collections::{BTreeSet, HashSet};
use std::sync::atomic::AtomicBool;

use ::shared::UnresolvedReference;

use super::copy_base_references::copy_base_references;
use super::key_complete_batches::key_complete_batches;
use super::layered_store::LayeredStore;
use super::shadowed_reads::ShadowedReads;
use super::visible_base_key_rows::visible_base_key_rows;
use crate::database::base::store_error::StoreError;
use crate::database::keys::ReferenceKey;
use crate::database::query::text_in_chunks::IN_CHUNK;
use crate::layer_file::OverrideCause;

impl LayeredStore {
    pub(in crate::database) fn copy_listed_parked_base_references(
        &self,
        parked: impl FnOnce(&ShadowedReads) -> Result<Vec<UnresolvedReference>, StoreError>,
        causes: impl Fn(&ReferenceKey) -> BTreeSet<OverrideCause>,
        stop: Option<&AtomicBool>,
    ) -> Result<bool, StoreError> {
        let shadow = self.write_shadow()?;
        let parked = parked(&shadow)?;
        if shared::stop_requested(stop) {
            return Ok(true);
        }
        let mut keys = HashSet::new();
        let mut parked_ids = HashSet::new();
        for reference in &parked {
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
        self.write_copying_references(|rows| {
            let mut copied_keys = HashSet::new();
            for batch in batches {
                if shared::stop_requested(stop) {
                    return Ok((true, copied_keys));
                }
                copy_base_references(
                    rows,
                    batch,
                    |reference| reference.row_id.is_some_and(|id| parked_ids.contains(&id)),
                    &causes,
                )?;
                copied_keys.extend(batch.iter().map(ReferenceKey::from));
            }
            Ok((false, copied_keys))
        })
    }
}
