use std::collections::HashSet;

use super::incoming_edge::IncomingEdge;
use ::store::layer_file::LayerHides;

pub(super) fn mark_below_rows(hides: &LayerHides, incoming: &mut [IncomingEdge]) {
    let held: HashSet<&str> = hides.held_paths.iter().map(String::as_str).collect();
    let edges = hides.hidden_edges.iter().map(|key| (key.source.as_str(), key.line, key.col));
    let references =
        hides.hidden_references.iter().map(|key| (key.from_node_id.as_str(), Some(key.line), Some(key.col)));
    let sites: HashSet<(&str, Option<u32>, Option<u32>)> = edges.chain(references).collect();
    for found in incoming {
        let edge = &found.edge;
        found.below = !held.contains(found.source_file.as_str())
            && !sites.contains(&(edge.source.as_str(), edge.line, edge.column));
    }
}
