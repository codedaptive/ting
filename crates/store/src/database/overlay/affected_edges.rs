use std::collections::{HashMap, HashSet};

use super::hidden_region::HiddenRegion;
use super::node_pairs_in::node_pairs_in;
use super::overlay_base::OverlayBase;
use crate::database::keys::EdgeKey;
use crate::{Store, StoreError};

pub(super) fn affected_edges(
    overlay: &Store,
    base: &dyn OverlayBase,
    region: &HiddenRegion,
    flips: &[&str],
) -> Result<HashSet<EdgeKey>, StoreError> {
    let layers: HashSet<_> = region.ids.keys().chain(region.edge_keys.keys().map(|k| &k.target))
        .map(String::as_str).collect();
    let paired: HashMap<String, String> =
        node_pairs_in(overlay.rows().as_ref(), "layer_node_id", &layers.into_iter().collect::<Vec<_>>())?
            .into_iter().map(|pair| (pair.layer_node_id, pair.base_node_id)).collect();
    let targets: HashSet<_> = flips.iter().copied().chain(region.pairs.keys().map(String::as_str))
        .chain(region.ids.keys().filter_map(|id| paired.get(id).map(String::as_str))).collect();
    let incoming = base.edges_into(&targets.into_iter().collect::<Vec<_>>(), &[])?;
    let mut keys = HashSet::new();
    for edge in base.edges_out_of(flips, &[])?.into_iter().chain(incoming) {
        keys.insert(EdgeKey::from(&edge));
    }
    let mut touched: HashSet<_> = region.edge_keys.keys().cloned().collect();
    for key in region.edge_keys.keys() {
        if let Some(target) = paired.get(&key.target) {
            touched.insert(EdgeKey { target: target.clone(), ..key.clone() });
        }
    }
    let sources: HashSet<_> = region.edge_keys.keys().map(|k| k.source.as_str()).collect();
    let kinds: HashSet<_> = region.edge_keys.keys().map(|k| k.kind).collect();
    let sources: Vec<_> = sources.into_iter().collect();
    for edge in base.edges_out_of(&sources, &kinds.into_iter().collect::<Vec<_>>())? {
        let key = EdgeKey::from(&edge);
        if touched.contains(&key) {
            keys.insert(key);
        }
    }
    Ok(keys)
}
