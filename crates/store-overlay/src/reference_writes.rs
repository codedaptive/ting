//! `ReferenceWrites for LayeredStore`: the reference writes over a stack.

use crate::LayeredStore;
use graph_api::ReferenceWrites;
use graph_data::EdgeKey;
use graph_data::GraphError;
use graph_data::ReferenceKey;
use shared_model::Language;
use shared_model::UnresolvedReference;
use std::collections::BTreeSet;
use std::collections::HashSet;
use store_kit::StoreError;
use store_overrides::copy_base_references;
use store_overrides::delete_merged_edges;
use store_overrides::hide_base_reference;
use store_parking::parked_values;
use store_shadow::visible_base_references;
use store_shadow::ShadowedReads;
use reference_data::member_tail;
use reference_data::reference_name_tail;
use store_writes::reference_key_rows;
use store_writes::reference_values;

/// Each write answers what a single index answers after the same writes, naming rows by key or name. An
/// overlay row is changed in place; a visible base row is hidden by its key (`reference_overrides`) and, when the
/// write changes rather than deletes it, written into the overlay changed. The requeues first bring the base's
/// parked rows they may reopen into the overlay unchanged (`copy_parked_base_references`), then run as the overlay's
/// own requeue, so their selection and counts are the single index's over the merged view. Writes do not check the
/// pin (`write_shadow`).
impl ReferenceWrites for LayeredStore {
    fn park_references_by_key(&self, keys: &[ReferenceKey]) -> Result<usize, GraphError> {
        let shadow = self.stack.write_shadow()?;
        let base_rows = base_rows_by_key(self, &shadow, keys)?;
        Ok(store_handle::database(&self.stack.overlay).write_transaction(|rows| {
            let mut changed = 0;
            for (key, base) in keys.iter().zip(&base_rows) {
                let values = parked_values(&key.reference_name, key.reference_kind);
                changed += rows.update("unresolved_refs", values, &reference_key_rows(key)).map_err(StoreError::Kit)?;
                changed += copy_base_references(rows, base, |_| true)?;
            }
            Ok(changed)
        })?)
    }

    fn delete_references_by_key(&self, keys: &[ReferenceKey]) -> Result<usize, GraphError> {
        let shadow = self.stack.write_shadow()?;
        let base_rows = base_rows_by_key(self, &shadow, keys)?;
        Ok(store_handle::database(&self.stack.overlay).write_transaction(|rows| {
            let mut removed = 0;
            for (key, base) in keys.iter().zip(&base_rows) {
                removed += rows.delete("unresolved_refs", &reference_key_rows(key)).map_err(StoreError::Kit)?;
                if !base.is_empty() {
                    hide_base_reference(rows, key)?;
                    removed += base.len();
                }
            }
            Ok(removed)
        })?)
    }

    fn requeue_parked_references(&self, names: Option<&[&str]>) -> Result<usize, GraphError> {
        store_overrides::copy_parked_base_references(&self.stack, |reference| {
            names.map_or(true, |names| names.contains(&tail(reference).as_str()))
        })?;
        Ok(self.stack.overlay.requeue_parked_references(names)?)
    }

    fn requeue_parked_references_by_language(
        &self,
        language: Language,
        segments: Option<&[&str]>,
    ) -> Result<(usize, BTreeSet<String>), GraphError> {
        store_overrides::copy_parked_base_references(&self.stack, |reference| {
            reference.language == Some(language)
                && segments.map_or(true, |parts| reference.reference_name.split('.').any(|part| parts.contains(&part)))
        })?;
        Ok(self.stack.overlay.requeue_parked_references_by_language(language, segments)?)
    }

    /// The copy takes every parked row any of the selection's lookups could match (its tail, or for a row parked
    /// under a module its whole name, its member tail or a receiver prefix), so the per-key ceilings count the
    /// merged view's populations.
    fn requeue_retryable_parked_references(
        &self,
        names: &[&str],
        per_name_ceiling: usize,
        per_module_ceiling: usize,
    ) -> Result<usize, GraphError> {
        store_overrides::copy_parked_base_references(&self.stack, |reference| {
            let tail = tail(reference);
            let name = reference.reference_name.as_str();
            names.contains(&tail.as_str())
                || (tail.starts_with("module:")
                    && (names.contains(&name)
                        || names.contains(&member_tail(name))
                        || names.iter().any(|receiver| name.starts_with(&format!("{receiver}.")))))
        })?;
        Ok(self.stack.overlay.requeue_retryable_parked_references(names, per_name_ceiling, per_module_ceiling)?)
    }

    /// The edges deleted from the merged view (`delete_merged_edges`) and `references` stored pending in the
    /// overlay, in one overlay transaction. Returns the merged edges that went.
    fn replace_edges_by_key_with_references(
        &self,
        edge_keys: &[EdgeKey],
        references: &[UnresolvedReference],
    ) -> Result<usize, GraphError> {
        let shadow = self.stack.write_shadow()?;
        Ok(store_handle::database(&self.stack.overlay).write_transaction(|rows| {
            let removed = delete_merged_edges(rows, &*self.stack.base, &shadow, edge_keys)?;
            for reference in references {
                rows.insert("unresolved_refs", reference_values(reference)?).map_err(StoreError::Kit)?;
            }
            Ok(removed)
        })?)
    }
}

/// For each of `keys`, the visible base rows it names, or none for a repeat of an earlier key: the first one hides
/// them, so a single index's second write of the key finds only the rows the overlay now holds.
fn base_rows_by_key(
    layer: &LayeredStore,
    shadow: &ShadowedReads,
    keys: &[ReferenceKey],
) -> Result<Vec<Vec<UnresolvedReference>>, StoreError> {
    let mut seen = HashSet::new();
    keys.iter()
        .map(
            |key| {
                if seen.insert(key) {
                    visible_base_references(&*layer.stack.base, shadow, key)
                } else {
                    Ok(Vec::new())
                }
            },
        )
        .collect()
}

/// The tail `park_references` parks `reference` under (`parked_values`' `name_tail`).
fn tail(reference: &UnresolvedReference) -> String {
    reference_name_tail(&reference.reference_name, Some(reference.reference_kind.as_str()))
}
