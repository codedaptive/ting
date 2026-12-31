use std::ops::Bound::{Excluded, Included, Unbounded};

use persistence_kit::{Column, StoragePredicate, TypedValue};
use ::shared::UnresolvedReference;

use super::layered_store::LayeredStore;
use super::shadowed_reads::ShadowedReads;
use crate::database::base::store_error::StoreError;
use crate::database::query::prerequisite_kinds_term::prerequisite_kinds_term;
use crate::database::query::query_mapped::query_mapped;
use crate::database::query::text_eq::text_eq;
use crate::database::query::text_in_chunks::IN_CHUNK;
use crate::row::unresolved_reference_from_row;

impl LayeredStore {
    pub(in crate::database) fn pending_in_place(
        &self,
        shadow: &ShadowedReads,
        after: i64,
        upper: Option<i64>,
        limit: usize,
        prerequisites: Option<bool>,
        keep: impl Fn(&UnresolvedReference) -> bool,
    ) -> Result<Vec<UnresolvedReference>, StoreError> {
        if upper.is_some_and(|last| last <= after) || shadow.in_place.is_empty() {
            return Ok(Vec::new());
        }
        let mut locals = shadow.in_place_by_base
            .range((Excluded(after), upper.map_or(Unbounded, Included)))
            .map(|(_, &local)| TypedValue::Int(local));
        let rows = self.overlay.rows();
        let mut found = Vec::new();
        while found.len() < limit {
            let ids: Vec<_> = locals.by_ref().take(limit.clamp(1000, IN_CHUNK)).collect();
            if ids.is_empty() {
                break;
            }
            let mut terms = vec![
                StoragePredicate::In(Column::new("unresolved_refs", "id"), ids),
                text_eq("unresolved_refs", "status", "pending"),
                StoragePredicate::IsNotNull(Column::new("unresolved_refs", "copy_ordinal")),
            ];
            terms.extend(prerequisite_kinds_term(prerequisites));
            let mut chunk = query_mapped(
                rows.as_ref(),
                "unresolved_refs",
                Some(&StoragePredicate::And(terms)),
                &[],
                None,
                unresolved_reference_from_row,
            )?;
            chunk.retain_mut(|reference| {
                reference.row_id = reference.row_id.and_then(|id| shadow.in_place.get(&id).copied());
                reference.row_id.is_some() && keep(reference)
            });
            chunk.sort_unstable_by_key(|reference| reference.row_id);
            found.extend(chunk.into_iter().take(limit - found.len()));
        }
        Ok(found)
    }
}
