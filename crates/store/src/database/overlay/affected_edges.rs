use std::collections::HashSet;

use super::hidden_region::HiddenRegion;
use super::overlay_base::OverlayBase;
use crate::database::keys::EdgeKey;
use crate::StoreError;

pub(super) fn affected_edges(base: &dyn OverlayBase, region: &HiddenRegion, flips: &[&str]) -> Result<HashSet<EdgeKey>, StoreError> {
    let mut keys = HashSet::new();
    for edge in base.edges_out_of(flips, &[])?.into_iter().chain(base.edges_into(flips, &[])?) {
        keys.insert(EdgeKey::from(&edge));
    }
    let sources: Vec<_> = region.edge_keys.keys().map(|k| k.source.as_str()).collect();
    let kinds: HashSet<_> = region.edge_keys.keys().map(|k| k.kind).collect();
    for edge in base.edges_out_of(&sources, &kinds.into_iter().collect::<Vec<_>>())? {
        let key = EdgeKey::from(&edge);
        if region.edge_keys.contains_key(&key) {
            keys.insert(key);
        }
    }
    Ok(keys)
}
