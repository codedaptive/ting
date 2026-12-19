use std::collections::{HashMap, HashSet};

use persistence_kit::{RowStore, StoragePredicate};

use super::overlay_base::OverlayBase;
use super::pair_copies::pair_copies;
use super::shadowed_reads::ShadowedReads;
use crate::database::base::store_error::StoreError;
use crate::database::keys::ReferenceKey;
use crate::database::query::ascending::ascending;
use crate::database::query::query_mapped::query_mapped;
use crate::row::{unresolved_reference_from_row, ColumnSource, KitRow, RowError, SqlValue};

pub(super) fn in_place_references(
    rows: &dyn RowStore,
    base: &dyn OverlayBase,
    shadow: &ShadowedReads,
    predicate: &StoragePredicate,
    include: impl Fn(&ReferenceKey) -> bool,
    groups: &mut HashMap<ReferenceKey, Vec<Option<i64>>>,
) -> Result<Vec<(i64, i64)>, StoreError> {
    let order = ascending("unresolved_refs", &["id"]);
    let copies: Vec<_> = query_mapped(rows, "unresolved_refs", Some(predicate), &order, None, copy_of)?
        .into_iter()
        .flatten()
        .filter(|(_, key, _)| include(key))
        .collect();
    let mut missing = HashMap::new();
    for (_, key, _) in &copies {
        if !groups.contains_key(key) {
            missing.entry(key.clone()).or_insert_with(Vec::new);
        }
    }
    if !missing.is_empty() {
        let ids: HashSet<_> = missing.keys().map(|key| key.from_node_id.as_str()).collect();
        let kinds: HashSet<_> = missing.keys().map(|key| key.reference_kind).collect();
        let ids: Vec<_> = ids.into_iter().collect();
        let kinds: Vec<_> = kinds.into_iter().collect();
        for row in base.references_from_nodes_base(&ids, &kinds)? {
            if let Some(group) = missing.get_mut(&ReferenceKey::from(&row)) {
                group.push(row.row_id);
            }
        }
        groups.extend(missing);
    }
    Ok(pair_copies(&copies, groups, |id| shadow.hides_node(id)))
}

fn copy_of(row: &KitRow) -> Result<Option<(i64, ReferenceKey, usize)>, RowError> {
    let Some(SqlValue::Integer(value)) = row.column("copy_ordinal") else { return Ok(None) };
    let Ok(ordinal) = usize::try_from(*value) else { return Ok(None) };
    let reference = unresolved_reference_from_row(row)?;
    Ok(reference.row_id.map(|id| (id, ReferenceKey::from(&reference), ordinal)))
}
