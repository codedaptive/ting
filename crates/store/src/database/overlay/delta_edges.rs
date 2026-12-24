use std::collections::{HashMap, HashSet};

use super::delta_pair_maps::delta_pair_maps;
use super::hidden_region::HiddenRegion;
use super::hidden_totals::HiddenTotals;
use crate::database::keys::EdgeKey;
use crate::database::query::query_mapped::query_mapped;
use crate::database::query::text_in_chunks::text_in_chunks;
use crate::row::edge_from_row;
use crate::row::read::text;
use crate::{Store, StoreError};

pub(super) fn delta_edges(
    overlay: &Store,
    region: &HiddenRegion,
    keys: &HashSet<EdgeKey>,
    content: &HashMap<String, [bool; 2]>,
    totals: &mut [HiddenTotals; 2],
) -> Result<(), StoreError> {
    let pairs = live_pairs(overlay, keys, content)?;
    let ids: HashSet<_> = pairs.values().chain(region.pairs.values()).flatten().map(String::as_str).collect();
    let nodes = overlay.nodes_by_ids(&ids.into_iter().collect::<Vec<_>>())?.into_iter().map(|node| node.id).collect();
    let maps = delta_pair_maps(region, &pairs, &nodes, content);
    let sources: HashSet<_> = keys.iter().map(|key| key.source.as_str()).collect();
    let sources: Vec<_> = sources.into_iter().collect();
    let mut own = HashSet::new();
    let mut overrides = HashSet::new();
    for (table, live) in [("edges", &mut own), ("edge_overrides", &mut overrides)] {
        for predicate in text_in_chunks(table, "source", &sources) {
            let edges = query_mapped(overlay.rows().as_ref(), table, Some(&predicate), &[], None, edge_from_row)?;
            live.extend(edges.iter().map(EdgeKey::from));
        }
    }
    for key in keys {
        let overridden = overrides.contains(key);
        let overrides = [region.edge_keys.get(key).map_or(overridden, |state| state.0), overridden];
        for i in 0..2 {
            let shown = maps[i].get(key.target.as_str()).map(|target| EdgeKey {
                target: String::from(*target), ..key.clone()
            });
            let shown = shown.as_ref().unwrap_or(key);
            let local = match (i, region.edge_keys.get(shown)) {
                (0, Some(state)) => state.1,
                _ => own.contains(shown),
            };
            if overrides[i] || local || content.get(&key.source).is_some_and(|state| state[i]) {
                *totals[i].edges.entry(key.kind).or_default() += 1;
            }
        }
    }
    Ok(())
}

fn live_pairs(
    overlay: &Store,
    keys: &HashSet<EdgeKey>,
    content: &HashMap<String, [bool; 2]>,
) -> Result<HashMap<String, Vec<String>>, StoreError> {
    let targets: HashSet<_> = keys.iter().map(|key| key.target.as_str())
        .filter(|id| content.get(*id).is_some_and(|state| state.contains(&true))).collect();
    let mut pairs = HashMap::<String, Vec<String>>::new();
    for predicate in text_in_chunks("layer_node_pairs", "base_node_id", &targets.into_iter().collect::<Vec<_>>()) {
        let rows = query_mapped(overlay.rows().as_ref(), "layer_node_pairs", Some(&predicate), &[], None, |row| {
            Ok((text(row, "base_node_id")?, text(row, "layer_node_id")?))
        })?;
        for (base, layer) in rows {
            pairs.entry(base).or_default().push(layer);
        }
    }
    Ok(pairs)
}
