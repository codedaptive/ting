//! `GraphTraverser::get_impact_radius`: what could break if a node changes.

use std::collections::{HashMap, HashSet};

use ::shared_model::EdgeKind;
use ::shared_model::NodeKind;

use super::depth_visits::{enter_at_depth, nearer_than_before};
use super::graph_traverser::GraphTraverser;
use super::subgraph::Subgraph;

/// Kinds whose members are part of the symbol: a change to the container reaches its members' dependents.
const CONTAINER_KINDS: [NodeKind; 8] = [
    NodeKind::Class,
    NodeKind::Interface,
    NodeKind::Struct,
    NodeKind::Union,
    NodeKind::Trait,
    NodeKind::Protocol,
    NodeKind::Module,
    NodeKind::Enum,
];

struct Walk {
    max_depth: u32,
    visited: HashMap<String, u32>,
    expanded: HashSet<String>,
}

impl GraphTraverser<'_> {
    /// The focus and its dependents within `max_depth` hops (the fork's default is 3), following incoming edges of
    /// every kind but `contains`: a container does not depend on its members, and climbing that edge would pull in
    /// every sibling (fork #536). A container's members are walked at its own depth. Each node's incoming edges are
    /// recorded on its first expansion, whether or not their source was already collected (fork #1089), and a node
    /// reached again by a shorter path is expanded again (fork #1974). Empty when the node does not exist.
    pub fn get_impact_radius(&self, node_id: &str, max_depth: u32) -> Subgraph {
        let Some(focal) = self.reader.node_by_id(node_id) else {
            return Subgraph::default();
        };
        let mut sub = Subgraph {
            roots: vec![node_id.to_string()],
            ..Subgraph::default()
        };
        sub.insert(focal);
        let mut walk = Walk {
            max_depth,
            visited: HashMap::new(),
            expanded: HashSet::new(),
        };
        self.impact_step(node_id, 0, &mut sub, &mut walk);
        sub
    }

    fn impact_step(&self, node_id: &str, depth: u32, sub: &mut Subgraph, walk: &mut Walk) {
        if !enter_at_depth(&mut walk.visited, node_id, depth) || depth >= walk.max_depth {
            return;
        }
        let first_expansion = walk.expanded.insert(node_id.to_string());

        let is_container = self
            .reader
            .node_by_id(node_id)
            .is_some_and(|n| CONTAINER_KINDS.contains(&n.kind));
        if is_container {
            let contains = self.reader.outgoing_edges(node_id, &[EdgeKind::Contains]);
            let ids: Vec<String> = contains.iter().map(|e| e.target.clone()).collect();
            let children = if ids.is_empty() {
                HashMap::new()
            } else {
                self.reader.nodes_by_ids(&ids)
            };
            for edge in contains {
                let Some(child) = children.get(&edge.target) else {
                    continue;
                };
                if !nearer_than_before(&walk.visited, &child.id, depth) {
                    continue;
                }
                if !sub.contains(&child.id) {
                    sub.insert(child.clone());
                    sub.edges.push(edge);
                }
                self.impact_step(&child.id, depth, sub, walk);
            }
        }

        let incoming: Vec<_> = self
            .reader
            .incoming_edges(node_id, &[])
            .into_iter()
            .filter(|e| e.kind != EdgeKind::Contains)
            .collect();
        if incoming.is_empty() {
            return;
        }
        let ids: Vec<String> = incoming.iter().map(|e| e.source.clone()).collect();
        let sources = self.reader.nodes_by_ids(&ids);
        for edge in incoming {
            let Some(source) = sources.get(&edge.source) else {
                continue;
            };
            if first_expansion {
                sub.edges.push(edge);
            }
            if nearer_than_before(&walk.visited, &source.id, depth + 1) {
                sub.insert(source.clone());
                self.impact_step(&source.id, depth + 1, sub, walk);
            }
        }
    }
}
