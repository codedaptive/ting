use std::collections::{HashMap, HashSet};

use super::affected_edges::affected_edges;
use super::delta_edges::delta_edges;
use super::delta_paths::delta_paths;
use super::delta_pending::delta_pending;
use super::hidden_region::HiddenRegion;
use super::hidden_totals::HiddenTotals;
use super::overlay_base::OverlayBase;
use super::read_path_state::read_path_state;
use crate::{Store, StoreError};

pub(super) fn hidden_totals_delta(
    overlay: &Store,
    base: &dyn OverlayBase,
    region: &HiddenRegion,
) -> Result<HiddenTotals, StoreError> {
    let mut totals = Default::default();
    let mut content = delta_paths(overlay, base, region, &mut totals)?;
    let flips: Vec<_> = content.iter().filter(|(_, state)| state[0] != state[1]).map(|(id, _)| id.as_str()).collect();
    let edges = affected_edges(overlay, base, region, &flips)?;
    let endpoints: HashSet<_> = edges.iter().flat_map(|key| [&key.source, &key.target])
        .chain(region.reference_keys.keys().map(|key| &key.from_node_id))
        .filter(|id| !content.contains_key(*id)).map(String::as_str).collect();
    let nodes = base.nodes_by_ids(&endpoints.into_iter().collect::<Vec<_>>())?;
    let paths: Vec<_> = nodes.iter().map(|node| node.file_path.as_str()).collect();
    let files: HashMap<_, _> = base.files_by_paths(&paths)?.into_iter().map(|f| (f.path.clone(), f)).collect();
    let mut cached = HashMap::new();
    for node in nodes {
        let path = node.file_path;
        let hidden = match cached.get(&path) {
            Some(&hidden) => hidden,
            None => {
                let hidden = read_path_state(overlay.rows().as_ref(), &path)?.content_hidden(files.get(&path));
                cached.insert(path, hidden);
                hidden
            }
        };
        content.insert(node.id, [hidden; 2]);
    }
    delta_edges(overlay, region, &edges, &content, &mut totals)?;
    delta_pending(overlay, base, region, &content, &mut totals)?;
    let [before, mut after] = totals;
    after.sub(&before);
    Ok(after)
}
