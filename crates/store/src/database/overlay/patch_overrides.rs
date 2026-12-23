use super::shadowed_reads::ShadowedReads;
use super::written_keys::WrittenKeys;
use crate::database::keys::{EdgeKey, ReferenceKey};
use crate::database::query::query_mapped::query_mapped;
use crate::database::query::text_in_chunks::text_in_chunks;
use crate::row::{edge_from_row, unresolved_reference_from_row};
use crate::{Store, StoreError};

pub(super) fn patch_overrides(
    overlay: &Store,
    shadow: &mut ShadowedReads,
    keys: &WrittenKeys,
) -> Result<(), StoreError> {
    let rows = overlay.rows();
    let mut sources = Vec::with_capacity(keys.edge_keys.len());
    for key in &keys.edge_keys {
        shadow.edge_overrides.remove(key);
        sources.push(key.source.as_str());
    }
    for predicate in text_in_chunks("edge_overrides", "source", &sources) {
        let edges = query_mapped(rows.as_ref(), "edge_overrides", Some(&predicate), &[], None, edge_from_row)?;
        shadow.edge_overrides.extend(edges.iter().map(EdgeKey::from).filter(|key| keys.edge_keys.contains(key)));
    }
    let mut from_ids = Vec::with_capacity(keys.reference_keys.len());
    for key in &keys.reference_keys {
        shadow.reference_overrides.remove(key);
        from_ids.push(key.from_node_id.as_str());
    }
    for predicate in text_in_chunks("reference_overrides", "from_node_id", &from_ids) {
        let references = query_mapped(
            rows.as_ref(), "reference_overrides", Some(&predicate), &[], None, unresolved_reference_from_row,
        )?;
        shadow.reference_overrides.extend(
            references.iter().map(ReferenceKey::from).filter(|key| keys.reference_keys.contains(key)),
        );
    }
    Ok(())
}
