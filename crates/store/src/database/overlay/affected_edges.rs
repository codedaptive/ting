use std::collections::{HashMap, HashSet};

use super::hidden_region::HiddenRegion;
use super::overlay_base::OverlayBase;
use crate::database::keys::EdgeKey;
use crate::database::query::query_mapped::query_mapped;
use crate::database::query::text_in_chunks::text_in_chunks;
use crate::row::read::text;
use crate::{Store, StoreError};

pub(super) fn affected_edges(
    overlay: &Store,
    base: &dyn OverlayBase,
    region: &HiddenRegion,
    flips: &[&str],
) -> Result<HashSet<EdgeKey>, StoreError> {
    let layers: HashSet<_> = region.ids.keys().chain(region.edge_keys.keys().map(|k| &k.target))
        .map(String::as_str).collect();
    let mut paired = HashMap::<String, String>::new();
    for predicate in text_in_chunks("layer_node_pairs", "layer_node_id", &layers.into_iter().collect::<Vec<_>>()) {
        paired.extend(query_mapped(overlay.rows().as_ref(), "layer_node_pairs", Some(&predicate), &[], None, |row| {
            Ok((text(row, "layer_node_id")?, text(row, "base_node_id")?))
        })?);
    }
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
