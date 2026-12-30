use std::collections::BTreeMap;

use persistence_kit::TypedValue;

use super::add_copy_causes::add_copy_causes;
use super::copy_base_rows::copy_base_rows;
use super::layered_store::LayeredStore;
use super::retryable_eligible_ids::retryable_eligible_ids;
use super::retryable_name_causes::retryable_name_causes;
use super::visible_base_key_rows::visible_base_key_rows;
use crate::database::base::store_error::StoreError;
use crate::database::keys::ReferenceKey;
use crate::database::query::text_in_chunks::IN_CHUNK;
use crate::database::writes::parked_values::parked_values;
use crate::database::writes::reference_ids_in::reference_ids_in;
use crate::database::writes::requeue_retryable_parked_rows::requeue_retryable_parked_rows;

impl LayeredStore {
    pub(super) fn requeue_retryable_with_merged_ceilings(
        &self,
        names: &[&str],
        per_name_ceiling: usize,
        per_module_ceiling: usize,
    ) -> Result<usize, StoreError> {
        if names.is_empty() {
            return self.write_patching_shadow(Default::default(), Default::default(), |rows, _| {
                requeue_retryable_parked_rows(rows, names, per_name_ceiling, per_module_ceiling)
            });
        }
        let shadow = self.write_shadow()?;
        let mut base = self.base.failed_retryable_candidates(names)?;
        base.retain(|candidate| !shadow.hides_reference_key(&candidate.key));
        let causes = retryable_name_causes(&base);
        let mut overlay = self.overlay.failed_retryable_candidates(names)?;
        let (base_ids, overlay_ids) = retryable_eligible_ids(
            &base,
            &overlay,
            names,
            per_name_ceiling,
            per_module_ceiling,
        );
        overlay.retain(|candidate| overlay_ids.contains(&candidate.row_id));
        let overlay_causes = retryable_name_causes(&overlay);
        let mut copies = if base_ids.is_empty() {
            Vec::new()
        } else {
            let ids: Vec<_> = base_ids.iter().copied().collect();
            let rows = self.base.references_by_row_ids(&ids)?;
            if self.base.pending_references_after(0, 1, None)?.is_empty() {
                rows
            } else {
                let keys = rows.iter().map(ReferenceKey::from).collect();
                visible_base_key_rows(&*self.base, &shadow, &keys, None)?.value
            }
        };
        copies.sort_by_key(|reference| reference.row_id);
        drop(shadow);
        let overlay_ids: Vec<_> = overlay_ids.into_iter().collect();
        self.write_patching_shadow(Default::default(), Default::default(), |rows, shadow| {
            let pending = BTreeMap::from([("status".into(), TypedValue::Text("pending".into()))]);
            copy_base_rows(
                rows,
                &copies,
                |reference| {
                    if !base_ids.contains(&reference.row_id?) {
                        return None;
                    }
                    let mut values = parked_values(&reference.reference_name, reference.reference_kind);
                    values.extend(pending.clone());
                    Some(values)
                },
                |key| causes.get(key).cloned().unwrap_or_default(),
            )?;
            let mut changed = base_ids.len();
            for chunk in overlay_ids.chunks(IN_CHUNK) {
                let predicate = reference_ids_in(chunk);
                add_copy_causes(rows, shadow, &predicate, |_, key| overlay_causes.get(key))?;
                changed += rows
                    .update("unresolved_refs", pending.clone(), &predicate)
                    .map_err(StoreError::Kit)?;
            }
            Ok(changed)
        })
    }
}
