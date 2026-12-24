use std::collections::{HashMap, HashSet};

use super::hidden_region::HiddenRegion;

pub(super) fn delta_pair_maps<'a>(
    region: &'a HiddenRegion,
    live: &'a HashMap<String, Vec<String>>,
    nodes: &HashSet<String>,
    content: &HashMap<String, [bool; 2]>,
) -> [HashMap<&'a str, &'a str>; 2] {
    let mut before = HashMap::new();
    let mut after = HashMap::new();
    for (base, layers) in live {
        if !content.get(base).is_some_and(|state| state[1]) {
            continue;
        }
        if let Some(layer) = layers.iter().rev().find(|id| nodes.contains(*id)) {
            after.insert(base.as_str(), layer.as_str());
        }
    }
    let unchanged = live.iter().filter(|(base, _)| !region.pairs.contains_key(*base));
    for (base, layers) in region.pairs.iter().chain(unchanged) {
        if !content.get(base).is_some_and(|state| state[0]) {
            continue;
        }
        let present = |id: &&String| region.ids.get(*id).copied().unwrap_or_else(|| nodes.contains(*id));
        if let Some(layer) = layers.iter().rev().find(present) {
            before.insert(base.as_str(), layer.as_str());
        }
    }
    [before, after]
}
