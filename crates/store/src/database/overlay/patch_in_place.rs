use std::collections::HashSet;

use persistence_kit::{Column, StoragePredicate, TypedValue};

use super::in_place_references::in_place_references;
use super::overlay_base::OverlayBase;
use super::shadowed_reads::ShadowedReads;
use super::written_keys::WrittenKeys;
use crate::database::query::text_in_chunks::text_in_chunks;
use crate::{Store, StoreError};

pub(super) fn patch_in_place(
    overlay: &Store,
    base: &dyn OverlayBase,
    mut shadow: ShadowedReads,
    keys: &WrittenKeys,
    changed_nodes: &HashSet<String>,
) -> Result<ShadowedReads, StoreError> {
    for id in &keys.removed_rows {
        shadow.in_place.remove(id);
    }
    let from_ids: Vec<_> = keys.from_node_ids.iter()
        .chain(changed_nodes)
        .chain(keys.reference_keys.iter().map(|key| &key.from_node_id))
        .map(String::as_str)
        .collect();
    let rows = overlay.rows();
    let mut groups = std::mem::take(&mut shadow.base_groups);
    for chunk in text_in_chunks("unresolved_refs", "from_node_id", &from_ids) {
        let predicate = StoragePredicate::And(vec![
            StoragePredicate::IsNotNull(Column::new("unresolved_refs", "copy_ordinal")),
            chunk,
        ]);
        let copies = rows.query_projected("unresolved_refs", &["id"], Some(&predicate), &[], None, None)
            .map_err(StoreError::Kit)?;
        for row in copies {
            if let Some(TypedValue::Int(id)) = row.values.get("id") {
                shadow.in_place.remove(id);
            }
        }
        let pairs = in_place_references(
            rows.as_ref(), base, &shadow, &predicate,
            |key| shadow.reference_overrides.contains(key),
            &mut groups,
        )?;
        shadow.in_place.extend(pairs);
    }
    shadow.base_groups = groups;
    Ok(shadow)
}
