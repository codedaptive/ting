use std::collections::{HashMap, HashSet};

use persistence_kit::RowStore;

use super::add_hidden_reference_causes::add_hidden_reference_causes;
use super::belongs_to_base::belongs_to_base;
use super::copy_base_key_groups::copy_base_key_groups;
use super::decode::decode;
use super::in_place_pairs::in_place_pairs;
use super::layered_store::LayeredStore;
use super::reference_copies::ReferenceCopies;
use super::shadowed_reads::ShadowedReads;
use crate::database::base::store_error::StoreError;
use crate::database::keys::{HideCauses, ReferenceKey};
use crate::database::query::projected::projected;
use crate::database::query::text_in_chunks::IN_CHUNK;
use crate::database::writes::reference_ids_in::reference_ids_in;
use crate::row::unresolved_reference_from_row;

pub(super) fn overlay_reference_ids(
    layer: &LayeredStore,
    rows: &dyn RowStore,
    shadow: &ShadowedReads,
    ids: &[i64],
    causes: &HideCauses<i64>,
) -> Result<(HashMap<i64, i64>, ReferenceCopies), StoreError> {
    let mut locals = HashMap::new();
    let mut wanted = HashSet::new();
    let mut key_causes: HideCauses<ReferenceKey> = HashMap::new();
    let mut keys = Vec::new();
    for &id in ids {
        if let Some(local) = own_local(layer, shadow, id) {
            locals.insert(id, local);
            continue;
        }
        if !belongs_to_base(layer.depth, id) {
            continue;
        }
        let Some(reference) = layer.base.reference_by_row_id(id)? else {
            continue;
        };
        let key = ReferenceKey::from(&reference);
        if shadow.hides_reference_key(&key) {
            add_hidden_reference_causes(rows, shadow, &key, causes.get(&id))?;
            continue;
        }
        wanted.insert(id);
        if !key_causes.contains_key(&key) {
            keys.push(key.clone());
        }
        key_causes.entry(key).or_default().extend(causes.get(&id).into_iter().flatten().cloned());
    }
    add_local_causes(rows, shadow, &locals, causes)?;
    copy_base_key_groups(rows, &*layer.base, shadow, &keys, &key_causes)?;
    let mut copies = Vec::with_capacity(keys.len());
    let mut groups = HashMap::new();
    for key in keys {
        let pairs = in_place_pairs(rows, &*layer.base, shadow, &key, &mut groups)?;
        locals.extend(pairs.iter().filter(|(_, id)| wanted.contains(id)).map(|&(local, id)| (id, local)));
        copies.push((key, pairs));
    }
    Ok((locals, (copies, groups)))
}

fn add_local_causes(
    rows: &dyn RowStore,
    shadow: &ShadowedReads,
    locals: &HashMap<i64, i64>,
    causes: &HideCauses<i64>,
) -> Result<(), StoreError> {
    if shadow.reference_overrides.is_empty() {
        return Ok(());
    }
    let by_local: HashMap<_, _> = locals
        .iter()
        .filter_map(|(id, &local)| causes.get(id).filter(|set| !set.is_empty()).map(|set| (local, set)))
        .collect();
    let ids: Vec<_> = by_local.keys().copied().collect();
    let columns = ["id", "from_node_id", "reference_name", "reference_kind", "line", "col"];
    for chunk in ids.chunks(IN_CHUNK) {
        for row in projected(rows, "unresolved_refs", &columns, &reference_ids_in(chunk))? {
            let reference = unresolved_reference_from_row(&row).map_err(StoreError::Row)?;
            add_hidden_reference_causes(
                rows,
                shadow,
                &ReferenceKey::from(&reference),
                reference.row_id.and_then(|id| by_local.get(&id).copied()),
            )?;
        }
    }
    Ok(())
}

fn own_local(layer: &LayeredStore, shadow: &ShadowedReads, id: i64) -> Option<i64> {
    if let Some(local) = shadow.in_place_local(id) {
        return Some(local);
    }
    let (depth, local) = decode(id);
    let own = !belongs_to_base(layer.depth, id) && depth == layer.depth && !shadow.in_place.contains_key(&local);
    own.then_some(local)
}
