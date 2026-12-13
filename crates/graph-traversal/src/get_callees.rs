//! `GraphTraverser::get_callees`: the nodes a node calls, to a depth.

use std::collections::{HashMap, HashSet};

use super::caller_edge_kinds::CALLER_EDGE_KINDS;
use super::depth_visits::{enter_at_depth, nearer_than_before};
use super::graph_traverser::GraphTraverser;
use super::node_edge::NodeEdge;

struct Walk {
    max_depth: u32,
    result: Vec<NodeEdge>,
    visited: HashMap<String, u32>,
    reported: HashSet<String>,
}

impl GraphTraverser<'_> {
    /// Callees of `node_id` within `max_depth` hops (the fork's default is 1), each reported once with the edge it
    /// was first found by, in walk order. A node is marked visited before the depth check, so a callee reached by
    /// two edges is not repeated at the boundary (fork #1086), and a node reached again by a shorter path is
    /// expanded again (fork #1974).
    pub fn get_callees(&self, node_id: &str, max_depth: u32) -> Vec<NodeEdge> {
        let mut walk = Walk {
            max_depth,
            result: Vec::new(),
            visited: HashMap::new(),
            reported: HashSet::from([node_id.to_string()]),
        };
        self.callees_step(node_id, 0, &mut walk);
        walk.result
    }

    fn callees_step(&self, node_id: &str, depth: u32, walk: &mut Walk) {
        if !enter_at_depth(&mut walk.visited, node_id, depth) || depth >= walk.max_depth {
            return;
        }
        let outgoing = self.reader.outgoing_edges(node_id, &CALLER_EDGE_KINDS);
        if outgoing.is_empty() {
            return;
        }
        let ids: Vec<String> = outgoing.iter().map(|e| e.target.clone()).collect();
        let callees = self.reader.nodes_by_ids(&ids);
        for edge in outgoing {
            let Some(callee) = callees.get(&edge.target) else {
                continue;
            };
            if !nearer_than_before(&walk.visited, &callee.id, depth + 1) {
                continue;
            }
            if walk.reported.insert(callee.id.clone()) {
                walk.result.push(NodeEdge {
                    node: callee.clone(),
                    edge,
                });
            }
            self.callees_step(&callee.id, depth + 1, walk);
        }
    }
}
