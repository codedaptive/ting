//! The downward walk of `build_type_hierarchy`: the fan.

use std::collections::{HashMap, HashSet};

use ::shared_model::EdgeKind;
use ::shared_model::Node;
use ::shared_model::Provenance;
use graph_reader::GraphReader;

use super::hierarchy_edges::{hierarchy_edges, to_entry, Way};
use super::hierarchy_entry::HierarchyEntry;
use super::hierarchy_relation::HierarchyRelation;
use super::level_order::sort_level;
use super::max_descendant_depth::MAX_DESCENDANT_DEPTH;
use super::max_descendants::MAX_DESCENDANTS;

/// What the downward walk found.
pub(super) struct Descendants {
    pub(super) entries: Vec<HierarchyEntry>,
    pub(super) direct_total: usize,
    pub(super) direct_implementers: usize,
    pub(super) bounded: bool,
}

/// Subtypes of `focus`, breadth-first so the cap trims the deepest end. One row per subtype, not per edge: a type
/// tied by both a parsed `extends` and a synthesized `implements` is one implementation, and `extends` wins the
/// relation because it is the one written in the file. Past `MAX_DESCENDANTS` rows stop, but depth-1 subtypes are
/// still counted and each listed parent learns how many of its subtypes are hidden; a level below the last one
/// walked marks the walk bounded too.
pub(super) fn walk_descendants(reader: &dyn GraphReader, focus: &Node) -> Descendants {
    let mut out = Descendants {
        entries: Vec::new(),
        direct_total: 0,
        direct_implementers: 0,
        bounded: false,
    };
    let mut by_id: HashMap<String, usize> = HashMap::new();
    let mut seen: HashSet<String> = HashSet::from([focus.id.clone()]);
    let mut frontier = vec![focus.id.clone()];
    let mut depth = 1;
    while depth <= MAX_DESCENDANT_DEPTH && !frontier.is_empty() {
        let edges = hierarchy_edges(reader, &frontier, Way::Down);
        if edges.is_empty() {
            break;
        }
        let ids: Vec<String> = edges.iter().map(|e| e.source.clone()).collect();
        let nodes = reader.nodes_by_ids(&ids);
        let mut level: Vec<HierarchyEntry> = Vec::new();
        let mut overflow: Vec<(String, usize)> = Vec::new();
        let mut level_seen: HashSet<String> = HashSet::new();
        for edge in edges {
            let Some(node) = nodes.get(&edge.source) else {
                continue;
            };
            if seen.contains(&node.id) {
                continue;
            }
            // A row already on this level; an overflowed one has no row and is counted again, as in the fork.
            if level_seen.contains(&node.id) {
                if let Some(existing) = level.iter_mut().find(|e| e.node.id == node.id) {
                    if existing.relation == HierarchyRelation::Implements
                        && edge.kind == EdgeKind::Extends
                    {
                        existing.relation = HierarchyRelation::Extends;
                        existing.synthesized = edge.provenance == Some(Provenance::Heuristic);
                        existing.edge = edge;
                    }
                    continue;
                }
            }
            if depth == 1 {
                out.direct_total += 1;
                out.direct_implementers += usize::from(edge.kind == EdgeKind::Implements);
            }
            level_seen.insert(node.id.clone());
            if out.entries.len() + level.len() >= MAX_DESCENDANTS {
                out.bounded = true;
                match overflow.iter_mut().find(|(p, _)| *p == edge.target) {
                    Some((_, count)) => *count += 1,
                    None => overflow.push((edge.target.clone(), 1)),
                }
                continue;
            }
            let parent = edge.target.clone();
            level.push(to_entry(node.clone(), depth, &parent, edge));
        }
        seen.extend(level.iter().map(|e| e.node.id.clone()));
        sort_level(&mut level);
        frontier = level.iter().map(|e| e.node.id.clone()).collect();
        for entry in level {
            by_id.insert(entry.node.id.clone(), out.entries.len());
            out.entries.push(entry);
        }
        for (parent, count) in overflow {
            if let Some(&at) = by_id.get(&parent) {
                out.entries[at].hidden_subtypes += count;
            }
        }
        if out.bounded {
            break;
        }
        if depth == MAX_DESCENDANT_DEPTH && !frontier.is_empty() {
            for edge in hierarchy_edges(reader, &frontier, Way::Down) {
                if seen.contains(&edge.source) {
                    continue;
                }
                out.bounded = true;
                if let Some(&at) = by_id.get(&edge.target) {
                    out.entries[at].hidden_subtypes += 1;
                }
            }
        }
        depth += 1;
    }
    out
}
