use crate::Store;
use graph_api::ReferenceWrites;
use graph_data::ReferenceKey;
use shared_model::Language;
use shared_model::UnresolvedReference;
use std::collections::BTreeSet;
use store_kit::StoreError;

impl Store {
    /// Mark each of `references` failed by its `row_id`, one transaction for all (the fork's
    /// `markReferencesFailedByRowIds`): `status` becomes `failed`, `name_tail` the reference's
    /// `reference_name_tail`, and `module_parked` 1 when that tail starts with `module:`. By row id, never by name,
    /// so a sibling reference with the same name in a later batch is not parked before it is tried (fork #1269). A
    /// reference without a `row_id` is skipped. Returns the number of rows changed.
    /// On an overlay write handle (`LayeredStore::into_store`) the row ids are the layered ids the handle's reads
    /// hand out, and it does the same to the merged view in one overlay transaction, writing neither the base nor a
    /// base row id into the overlay (`LayeredStore::layered_park_references`).
    pub fn park_references(&self, references: &[UnresolvedReference]) -> Result<usize, StoreError> {
        if let Some(layer) = self.layer() {
            return layer.layered_park_references(references);
        }
        store_writes::park_references(self.db(), references)
    }

    /// Mark every `unresolved_refs` row each of `keys` names failed, in one transaction; the key-named twin of
    /// `park_references`, with the same values (`parked_values`). The table has no unique constraint on the key's
    /// columns, so a key parks all its identical duplicate rows together, and a sibling with any key column
    /// different is not parked. Returns the number of rows changed.
    /// On an overlay write handle (`LayeredStore::into_store`) it writes the overlay only, never the base
    /// (`ReferenceWrites for LayeredStore`).
    pub fn park_references_by_key(&self, keys: &[ReferenceKey]) -> Result<usize, StoreError> {
        if let Some(layer) = self.layer() {
            return Ok(ReferenceWrites::park_references_by_key(layer, keys)?);
        }
        store_writes::park_references_by_key(self.db(), keys)
    }

    /// Delete every `unresolved_refs` row each of `keys` names, in one transaction; the key-named twin of
    /// `delete_references_by_row_id`. The table has no unique constraint on the key's columns, so a key
    /// removes all its identical duplicate rows together, and a sibling with any key column different stays. Returns
    /// the number of rows removed: an unknown key removes nothing, and a repeated key's second delete finds nothing.
    /// On an overlay write handle (`LayeredStore::into_store`) it writes the overlay only, never the base
    /// (`ReferenceWrites for LayeredStore`).
    pub fn delete_references_by_key(&self, keys: &[ReferenceKey]) -> Result<usize, StoreError> {
        if let Some(layer) = self.layer() {
            return Ok(ReferenceWrites::delete_references_by_key(layer, keys)?);
        }
        store_writes::delete_references_by_key(self.db(), keys)
    }

    /// Delete the `unresolved_refs` rows whose row id (`UnresolvedReference::row_id`) is in `row_ids`, in one
    /// transaction, one `DELETE ... WHERE id IN (...)` per `IN_CHUNK` ids in the order given (the fork's
    /// `deleteReferencesByRowIds`). By row id, never by caller and name, so a sibling reference with the same caller
    /// and name that a later batch has not tried stays (fork #1269). Returns the number of rows removed: an unknown id
    /// removes nothing, and a repeated id counts once.
    /// On an overlay write handle (`LayeredStore::into_store`) the row ids are the layered ids the handle's reads
    /// hand out, and it does the same to the merged view in one overlay transaction, writing neither the base nor a
    /// base row id into the overlay (`LayeredStore::layered_delete_references_by_row_id`).
    pub fn delete_references_by_row_id(&self, row_ids: &[i64]) -> Result<usize, StoreError> {
        if let Some(layer) = self.layer() {
            return layer.layered_delete_references_by_row_id(row_ids);
        }
        store_writes::delete_references_by_row_id(self.db(), row_ids)
    }

    /// Set `status` back to `pending` on parked references, in one transaction, for the next resolution pass to try
    /// again (the fork's re-open of failed references: `UPDATE unresolved_refs SET status = 'pending' WHERE status =
    /// 'failed' ...`). `None` re-opens every parked reference; `Some(names)` only those parked under one of `names`:
    /// the `name_tail` `park_references` wrote (`reference_name_tail`: a call's last segment, `module:<name>` for one
    /// waiting on a module), one `UPDATE` per `IN_CHUNK` names. `name_tail` and `module_parked` are left as they
    /// are, as the fork leaves its tail, and only ever read together with `status = 'failed'`. Returns the rows
    /// re-opened; a pending reference is never counted.
    /// On an overlay write handle (`LayeredStore::into_store`) it writes the overlay only, never the base
    /// (`ReferenceWrites for LayeredStore`).
    pub fn requeue_parked_references(&self, names: Option<&[&str]>) -> Result<usize, StoreError> {
        if let Some(layer) = self.layer() {
            return Ok(ReferenceWrites::requeue_parked_references(layer, names)?);
        }
        store_parking::requeue_parked_references(self.db(), names)
    }

    /// Reopen failed references of `language`: `None` matches all, `Some(&[])` none, and `Some(parts)` matches
    /// any whole, case-sensitive part of `reference_name.split('.')` (including empty parts). Return the updated
    /// row count and distinct matched files in either form. Pending rows and other languages are untouched.
    /// Selection and updates share one writer transaction; only status changes, preserving the parked tails.
    /// On an overlay write handle (`LayeredStore::into_store`)
    /// it writes the overlay only, never the base (`ReferenceWrites for LayeredStore`).
    pub fn requeue_parked_references_by_language(
        &self,
        language: Language,
        segments: Option<&[&str]>,
    ) -> Result<(usize, BTreeSet<String>), StoreError> {
        if let Some(layer) = self.layer() {
            return Ok(ReferenceWrites::requeue_parked_references_by_language(layer, language, segments)?);
        }
        store_parking::requeue_parked_references_by_language(self.db(), language, segments)
    }

    /// Requeue the fork's `getRetryableFailedReferences` selection: tail, module-parked whole name and member,
    /// plus receiver ranges. Over-ceiling keys are skipped whole; tail/member populations share a name ceiling,
    /// whole names and receivers each have independent name ceilings, and module tails use the module ceiling.
    /// Selection and status-only updates share one writer transaction. Return distinct rows changed, preserving
    /// every other field; even empty input commits one revision, and a reader is refused before any selection.
    /// On an overlay write handle (`LayeredStore::into_store`) it writes the overlay only, never the base
    /// (`ReferenceWrites for LayeredStore`).
    pub fn requeue_retryable_parked_references(
        &self,
        names: &[&str],
        per_name_ceiling: usize,
        per_module_ceiling: usize,
    ) -> Result<usize, StoreError> {
        if let Some(layer) = self.layer() {
            return Ok(ReferenceWrites::requeue_retryable_parked_references(
                layer,
                names,
                per_name_ceiling,
                per_module_ceiling,
            )?);
        }
        store_parking::requeue_retryable_parked_references(self.db(), names, per_name_ceiling, per_module_ceiling)
    }
}
