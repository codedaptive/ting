use std::collections::{BTreeSet, HashSet};
use std::sync::atomic::AtomicBool;

use ::shared::{Language, ReferenceKind, UnresolvedReference};

use super::add_hidden_reference_causes::add_hidden_reference_causes;
use super::add_named_copy_causes::add_named_copy_causes;
use super::add_reach_copy_causes::add_reach_copy_causes;
use super::copy_base_references::copy_base_references;
use super::delete_merged_edges::delete_merged_edges;
use super::hide_base_reference::hide_base_reference;
use super::layered_store::LayeredStore;
use super::shadowed_reads::ShadowedReads;
use super::visible_base_references::visible_base_references;
use crate::database::base::store_error::StoreError;
use crate::database::keys::{EdgeKey, HideCauses, ReferenceKey};
use crate::database::layered::ReferenceWrites;
use crate::database::writes::StopOutcome;
use crate::database::writes::parked_values::parked_values;
use crate::database::writes::reference_key_rows::reference_key_rows;
use crate::database::writes::reference_values::reference_values;
use crate::database::writes::requeue_parked_rows::requeue_parked_rows;
use crate::database::writes::requeue_parked_rows_by_language::requeue_parked_rows_by_language;
use crate::layer_file::OverrideCause;
use crate::reference_tail::reference_name_tail;

impl ReferenceWrites for LayeredStore {
    fn park_references_by_key(
        &self,
        keys: &[ReferenceKey],
        causes: &HideCauses<ReferenceKey>,
    ) -> Result<usize, StoreError> {
        let shadow = self.write_shadow()?;
        let base_rows = base_rows_by_key(self, &shadow, keys)?;
        drop(shadow);
        self.write_patching_shadow(Default::default(), Default::default(), |rows, shadow| {
            let mut changed = 0;
            for (key, base) in keys.iter().zip(&base_rows) {
                add_hidden_reference_causes(rows, shadow, key, causes.get(key))?;
                let values = parked_values(&key.reference_name, key.reference_kind);
                changed += rows.update("unresolved_refs", values, &reference_key_rows(key)).map_err(StoreError::Kit)?;
                changed += copy_base_references(rows, base, |_| true, |hidden| {
                    causes.get(hidden).cloned().unwrap_or_default()
                })?;
            }
            Ok(changed)
        })
    }

    fn delete_references_by_key(
        &self,
        keys: &[ReferenceKey],
        causes: &HideCauses<ReferenceKey>,
    ) -> Result<usize, StoreError> {
        let shadow = self.write_shadow()?;
        let base_rows = base_rows_by_key(self, &shadow, keys)?;
        drop(shadow);
        let none = BTreeSet::new();
        self.write_patching_shadow(Default::default(), Default::default(), |rows, shadow| {
            let mut removed = 0;
            for (key, base) in keys.iter().zip(&base_rows) {
                removed += rows.delete("unresolved_refs", &reference_key_rows(key)).map_err(StoreError::Kit)?;
                if base.is_empty() {
                    add_hidden_reference_causes(rows, shadow, key, causes.get(key))?;
                } else {
                    hide_base_reference(rows, key, causes.get(key).unwrap_or(&none))?;
                    removed += base.len();
                }
            }
            Ok(removed)
        })
    }

    fn requeue_parked_references(&self, names: Option<&[&str]>) -> Result<usize, StoreError> {
        if let Some(names) = names {
            self.copy_parked_base_references(
                |reference| names.contains(&tail(&reference.reference_name, reference.reference_kind).as_str()),
                |key| BTreeSet::from([OverrideCause::Name(tail(&key.reference_name, key.reference_kind))]),
                None,
            )?;
        }
        self.write_patching_shadow_exact(Default::default(), Default::default(), |rows, shadow| {
            let changed = requeue_parked_rows(rows, names, |predicate| {
                add_named_copy_causes(rows, shadow, predicate)
            })?;
            Ok((changed, (Vec::new(), None)))
        })
    }

    fn requeue_parked_references_by_language_with_stop(
        &self,
        language: Language,
        segments: Option<&[&str]>,
        reach: &BTreeSet<OverrideCause>,
        stop: Option<&AtomicBool>,
    ) -> Result<StopOutcome<(usize, BTreeSet<String>)>, StoreError> {
        if !reach.is_empty()
            && self.copy_parked_base_references(
                |reference| {
                    reference.language == Some(language)
                        && segments.map_or(true, |parts| {
                            reference.reference_name.split('.').any(|part| parts.contains(&part))
                        })
                },
                |_| reach.clone(),
                stop,
            )?
        {
            return Ok(StopOutcome { value: (0, BTreeSet::new()), stopped: true });
        }
        self.write_patching_shadow_exact(Default::default(), Default::default(), |rows, shadow| {
            let outcome = requeue_parked_rows_by_language(rows, language, segments, stop, |predicate| {
                add_reach_copy_causes(rows, shadow, predicate, reach)
            })?;
            Ok((outcome, (Vec::new(), None)))
        })
    }

    fn requeue_retryable_parked_references(
        &self,
        names: &[&str],
        per_name_ceiling: usize,
        per_module_ceiling: usize,
    ) -> Result<usize, StoreError> {
        self.requeue_retryable_with_merged_ceilings(names, per_name_ceiling, per_module_ceiling)
    }

    fn replace_edges_by_key_with_references_with_stop(
        &self,
        edge_keys: &[EdgeKey],
        references: &[UnresolvedReference],
        causes: &HideCauses<EdgeKey>,
        stop: Option<&AtomicBool>,
    ) -> Result<StopOutcome<usize>, StoreError> {
        if shared::stop_requested(stop) {
            return Ok(StopOutcome { value: 0, stopped: true });
        }
        self.write_patching_shadow_exact(Default::default(), Default::default(), |rows, shadow| {
            let removed = delete_merged_edges(rows, &*self.base, shadow, edge_keys, causes)?;
            for reference in references {
                rows.insert("unresolved_refs", reference_values(reference)?).map_err(StoreError::Kit)?;
            }
            Ok((StopOutcome { value: removed, stopped: false }, (Vec::new(), None)))
        })
    }
}

fn base_rows_by_key(
    layer: &LayeredStore,
    shadow: &ShadowedReads,
    keys: &[ReferenceKey],
) -> Result<Vec<Vec<UnresolvedReference>>, StoreError> {
    let mut seen = HashSet::new();
    keys.iter()
        .map(|key| {
            if seen.insert(key) {
                visible_base_references(&*layer.base, shadow, key)
            } else {
                Ok(Vec::new())
            }
        })
        .collect()
}

fn tail(reference_name: &str, reference_kind: ReferenceKind) -> String {
    reference_name_tail(reference_name, Some(reference_kind.as_str()))
}
