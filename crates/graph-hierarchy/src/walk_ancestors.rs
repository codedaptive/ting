//! The upward walk of `build_type_hierarchy`.

use std::collections::HashSet;

use ::shared_model::Node;
use graph_reader::GraphReader;

use super::hierarchy_edges::{hierarchy_edges, to_entry, Way};
use super::hierarchy_entry::HierarchyEntry;
use super::level_order::sort_level;
use super::max_ancestor_depth::MAX_ANCESTOR_DEPTH;

/// Supertypes of `focus`, level by level up to `MAX_ANCESTOR_DEPTH`. Several direct parents are normal (a class
/// extends one and implements three), so this is a breadth-first walk, nearest level first, each type once.
pub(super) fn walk_ancestors(reader: &dyn GraphReader, focus: &Node) -> Vec<HierarchyEntry> {
    let mut out: Vec<HierarchyEntry> = Vec::new();
    let mut seen: HashSet<String> = HashSet::from([focus.id.clone()]);
    let mut frontier = vec![focus.id.clone()];
    let mut depth = 1;
    while depth <= MAX_ANCESTOR_DEPTH && !frontier.is_empty() {
        let edges = hierarchy_edges(reader, &frontier, Way::Up);
        if edges.is_empty() {
            break;
        }
        let ids: Vec<String> = edges.iter().map(|e| e.target.clone()).collect();
        let nodes = reader.nodes_by_ids(&ids);
        let mut level = Vec::new();
        for edge in edges {
            let Some(node) = nodes.get(&edge.target) else {
                continue;
            };
            if !seen.insert(node.id.clone()) {
                continue;
            }
            let parent = edge.source.clone();
            level.push(to_entry(node.clone(), depth, &parent, edge));
        }
        sort_level(&mut level);
        frontier = level.iter().map(|e| e.node.id.clone()).collect();
        out.extend(level);
        depth += 1;
    }
    out
}
