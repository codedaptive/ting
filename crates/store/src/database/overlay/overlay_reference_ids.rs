use std::collections::{HashMap, HashSet};

use persistence_kit::RowStore;

use super::belongs_to_base::belongs_to_base;
use super::copy_base_key_groups::copy_base_key_groups;
use super::decode::decode;
use super::in_place_pairs::in_place_pairs;
use super::layered_store::LayeredStore;
use super::reference_copies::ReferenceCopies;
use super::shadowed_reads::ShadowedReads;
use crate::database::base::store_error::StoreError;
use crate::database::keys::ReferenceKey;

pub(super) fn overlay_reference_ids(
    layer: &LayeredStore,
    rows: &dyn RowStore,
    shadow: &ShadowedReads,
    ids: &[i64],
) -> Result<(HashMap<i64, i64>, ReferenceCopies), StoreError> {
    let mut locals = HashMap::new();
    let mut wanted = HashSet::new();
    let mut seen = HashSet::new();
    let mut keys = Vec::new();
    for &id in ids {
        if let Some(local) = own_local(layer, shadow, id) {
            locals.insert(id, local);
            continue;
        }
        if !belongs_to_base(layer.depth, id) {
            continue;
        }
        let Some(reference) = layer.base.reference_by_row_id(id)?.filter(|row| !shadow.hides_reference(row)) else {
            continue;
        };
        wanted.insert(id);
        let key = ReferenceKey::from(&reference);
        if seen.insert(key.clone()) {
            keys.push(key);
        }
    }
    copy_base_key_groups(rows, &*layer.base, shadow, &keys)?;
    let mut copies = Vec::with_capacity(keys.len());
    let mut groups = HashMap::new();
    for key in keys {
        let pairs = in_place_pairs(rows, &*layer.base, shadow, &key, &mut groups)?;
        locals.extend(pairs.iter().filter(|(_, id)| wanted.contains(id)).map(|&(local, id)| (id, local)));
        copies.push((key, pairs));
    }
    Ok((locals, (copies, groups)))
}

fn own_local(layer: &LayeredStore, shadow: &ShadowedReads, id: i64) -> Option<i64> {
    if let Some(local) = shadow.in_place_local(id) {
        return Some(local);
    }
    let (depth, local) = decode(id);
    let own = !belongs_to_base(layer.depth, id) && depth == layer.depth && !shadow.in_place.contains_key(&local);
    own.then_some(local)
}
