//! `LayeredStore::pending_in_place`: the pending overlay references that answer at a base row's position.

use persistence_kit::Column;
use persistence_kit::StoragePredicate;
use persistence_kit::TypedValue;
use shared_model::UnresolvedReference;
use store_kit::StoreError;
use store_query::prerequisite_kinds_term;
use store_query::query_mapped;
use store_query::text_eq;
use store_query::IN_CHUNK;
use store_row::unresolved_reference_from_row;
use store_shadow::ShadowedReads;
use store_shadow::Stack;

/// The overlay's pending references of the `prerequisites` kinds (as `Store::pending_references_after` filters
/// them) that answer in place of a base row (`ShadowedReads::in_place`), each with that base row's id, in no
/// particular order. One query per `IN_CHUNK` ids.
pub fn pending_in_place(
    layer: &Stack,
    shadow: &ShadowedReads,
    prerequisites: Option<bool>,
) -> Result<Vec<UnresolvedReference>, StoreError> {
    let ids: Vec<TypedValue> = shadow.in_place.keys().map(|id| TypedValue::Int(*id)).collect();
    let rows = store_handle::database(&layer.overlay).rows();
    let mut found = Vec::new();
    for chunk in ids.chunks(IN_CHUNK) {
        let mut terms = vec![
            text_eq("unresolved_refs", "status", "pending"),
            StoragePredicate::In(Column::new("unresolved_refs", "id"), chunk.to_vec()),
        ];
        terms.extend(prerequisite_kinds_term(prerequisites));
        let predicate = StoragePredicate::And(terms);
        found.extend(query_mapped(
            rows.as_ref(),
            "unresolved_refs",
            Some(&predicate),
            &[],
            None,
            unresolved_reference_from_row,
        )?);
    }
    for reference in &mut found {
        reference.row_id = reference.row_id.and_then(|id| shadow.in_place.get(&id).copied());
    }
    Ok(found)
}
