use persistence_kit::{Column, StoragePredicate};
use ::shared::UnresolvedReference;

use super::layered_store::LayeredStore;
use super::shadowed_reads::ShadowedReads;
use crate::database::base::store_error::StoreError;
use crate::database::query::prerequisite_kinds_term::prerequisite_kinds_term;
use crate::database::query::query_mapped::query_mapped;
use crate::database::query::text_eq::text_eq;
use crate::row::unresolved_reference_from_row;

impl LayeredStore {
    pub(in crate::database) fn pending_in_place(
        &self,
        shadow: &ShadowedReads,
        prerequisites: Option<bool>,
    ) -> Result<Vec<UnresolvedReference>, StoreError> {
        if shadow.in_place.is_empty() {
            return Ok(Vec::new());
        }
        let mut terms = vec![
            text_eq("unresolved_refs", "status", "pending"),
            StoragePredicate::IsNotNull(Column::new("unresolved_refs", "copy_ordinal")),
        ];
        terms.extend(prerequisite_kinds_term(prerequisites));
        let mut found = query_mapped(
            self.overlay.rows().as_ref(),
            "unresolved_refs",
            Some(&StoragePredicate::And(terms)),
            &[],
            None,
            unresolved_reference_from_row,
        )?;
        found.retain_mut(|reference| {
            reference.row_id = reference.row_id.and_then(|id| shadow.in_place.get(&id).copied());
            reference.row_id.is_some()
        });
        Ok(found)
    }
}
