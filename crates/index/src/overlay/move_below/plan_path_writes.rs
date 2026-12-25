use super::path_writes::PathWrites;
use crate::engine::pair_reindexed_nodes;
use shared::Node;
use std::collections::BTreeSet;
use store::layer_file::{HeldPath, NodePair};

pub(crate) fn plan_path_writes(
    entering: &BTreeSet<String>,
    staying: &BTreeSet<String>,
    own_blob: &dyn Fn(&str) -> Option<String>,
    layer_nodes: &dyn Fn(&str) -> Vec<Node>,
    below_nodes: &dyn Fn(&str) -> Vec<Node>,
) -> PathWrites {
    let mut writes = PathWrites::default();
    for path in entering {
        match own_blob(path) {
            Some(blob) => writes.held.push(HeldPath { path: path.clone(), blob_id: Some(blob) }),
            None => writes.tombstones.push(path.clone()),
        }
    }
    for path in entering.union(staying) {
        let below = below_nodes(path);
        let mut pairs = pair_reindexed_nodes(&below, &layer_nodes(path));
        let replacements = writes.pairs.entry(path.clone()).or_default();
        for node in below {
            match pairs.remove(&node.id) {
                Some(layer_node_id) => replacements.push(NodePair { layer_node_id, base_node_id: node.id }),
                None => writes.unpaired_below.push(node.id),
            }
        }
        replacements.sort_unstable();
    }
    writes.unpaired_below.sort_unstable();
    writes
}
