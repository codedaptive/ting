use std::collections::{HashMap, HashSet};

use super::hidden_region::HiddenRegion;
use super::hidden_totals::HiddenTotals;
use crate::database::keys::EdgeKey;
use crate::database::query::query_mapped::query_mapped;
use crate::database::query::text_in_chunks::text_in_chunks;
use crate::row::edge_from_row;
use crate::{Store, StoreError};

pub(super) fn delta_edges(
    overlay: &Store,
    region: &HiddenRegion,
    keys: &HashSet<EdgeKey>,
    content: &HashMap<String, [bool; 2]>,
    totals: &mut [HiddenTotals; 2],
) -> Result<(), StoreError> {
    let sources: Vec<_> = keys.iter().map(|key| key.source.as_str()).collect();
    let mut live = HashSet::new();
    for table in ["edges", "edge_overrides"] {
        for predicate in text_in_chunks(table, "source", &sources) {
            let edges = query_mapped(overlay.rows().as_ref(), table, Some(&predicate), &[], None, edge_from_row)?;
            live.extend(edges.iter().map(EdgeKey::from));
        }
    }
    for key in keys {
        let present = live.contains(key);
        let before = region.edge_keys.get(key).map_or(present, |&(overridden, local)| overridden || local);
        for (i, masked) in [before, present].into_iter().enumerate() {
            let hidden = |id: &str| content.get(id).is_some_and(|state| state[i]);
            if masked || hidden(&key.source) || hidden(&key.target) {
                *totals[i].edges.entry(key.kind).or_default() += 1;
            }
        }
    }
    Ok(())
}
