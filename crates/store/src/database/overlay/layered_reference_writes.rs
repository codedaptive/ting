use std::collections::{BTreeSet, HashSet};

use ::shared::{Language, UnresolvedReference};

use super::copy_base_references::copy_base_references;
use super::delete_merged_edges::delete_merged_edges;
use super::hide_base_reference::hide_base_reference;
use super::layered_store::LayeredStore;
use super::shadowed_reads::ShadowedReads;
use super::visible_base_references::visible_base_references;
use crate::database::base::store_error::StoreError;
use crate::database::keys::{EdgeKey, ReferenceKey};
use crate::database::layered::ReferenceWrites;
use crate::database::writes::parked_values::parked_values;
use crate::database::writes::reference_key_rows::reference_key_rows;
use crate::database::writes::reference_values::reference_values;
use crate::database::writes::requeue_parked_rows::requeue_parked_rows;
use crate::database::writes::requeue_parked_rows_by_language::requeue_parked_rows_by_language;
use crate::database::writes::requeue_retryable_parked_rows::requeue_retryable_parked_rows;
use crate::reference_tail::{member_tail, reference_name_tail};

impl ReferenceWrites for LayeredStore {
    fn park_references_by_key(&self, keys: &[ReferenceKey]) -> Result<usize, StoreError> {
        let shadow = self.write_shadow()?;
        let base_rows = base_rows_by_key(self, &shadow, keys)?;
        drop(shadow);
        self.write_patching_shadow(Default::default(), Default::default(), |rows, _| {
            let mut changed = 0;
            for (key, base) in keys.iter().zip(&base_rows) {
                let values = parked_values(&key.reference_name, key.reference_kind);
                changed += rows.update("unresolved_refs", values, &reference_key_rows(key)).map_err(StoreError::Kit)?;
                changed += copy_base_references(rows, base, |_| true)?;
            }
            Ok(changed)
        })
    }

    fn delete_references_by_key(&self, keys: &[ReferenceKey]) -> Result<usize, StoreError> {
        let shadow = self.write_shadow()?;
        let base_rows = base_rows_by_key(self, &shadow, keys)?;
        drop(shadow);
        self.write_patching_shadow(Default::default(), Default::default(), |rows, _| {
            let mut removed = 0;
            for (key, base) in keys.iter().zip(&base_rows) {
                removed += rows.delete("unresolved_refs", &reference_key_rows(key)).map_err(StoreError::Kit)?;
                if !base.is_empty() {
                    hide_base_reference(rows, key)?;
                    removed += base.len();
                }
            }
            Ok(removed)
        })
    }

    fn requeue_parked_references(&self, names: Option<&[&str]>) -> Result<usize, StoreError> {
        self.copy_parked_base_references(|reference| {
            names.map_or(true, |names| names.contains(&tail(reference).as_str()))
        })?;
        self.write_patching_shadow(Default::default(), Default::default(), |rows, _| {
            requeue_parked_rows(rows, names)
        })
    }

    fn requeue_parked_references_by_language(
        &self,
        language: Language,
        segments: Option<&[&str]>,
    ) -> Result<(usize, BTreeSet<String>), StoreError> {
        self.copy_parked_base_references(|reference| {
            reference.language == Some(language)
                && segments.map_or(true, |parts| reference.reference_name.split('.').any(|part| parts.contains(&part)))
        })?;
        self.write_patching_shadow(Default::default(), Default::default(), |rows, _| {
            requeue_parked_rows_by_language(rows, language, segments)
        })
    }

    fn requeue_retryable_parked_references(
        &self,
        names: &[&str],
        per_name_ceiling: usize,
        per_module_ceiling: usize,
    ) -> Result<usize, StoreError> {
        self.copy_parked_base_references(|reference| {
            let tail = tail(reference);
            let name = reference.reference_name.as_str();
            names.contains(&tail.as_str())
                || (tail.starts_with("module:")
                    && (names.contains(&name)
                        || names.contains(&member_tail(name))
                        || names.iter().any(|receiver| name.starts_with(&format!("{receiver}.")))))
        })?;
        self.write_patching_shadow(Default::default(), Default::default(), |rows, _| {
            requeue_retryable_parked_rows(rows, names, per_name_ceiling, per_module_ceiling)
        })
    }

    fn replace_edges_by_key_with_references(
        &self,
        edge_keys: &[EdgeKey],
        references: &[UnresolvedReference],
    ) -> Result<usize, StoreError> {
        self.write_patching_shadow(Default::default(), Default::default(), |rows, shadow| {
            let removed = delete_merged_edges(rows, &*self.base, shadow, edge_keys)?;
            for reference in references {
                rows.insert("unresolved_refs", reference_values(reference)?).map_err(StoreError::Kit)?;
            }
            Ok(removed)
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

fn tail(reference: &UnresolvedReference) -> String {
    reference_name_tail(&reference.reference_name, Some(reference.reference_kind.as_str()))
}
