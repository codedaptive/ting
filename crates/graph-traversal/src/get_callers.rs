//! `GraphTraverser::get_callers`: the nodes that call a node, to a depth.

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
    /// Callers of `node_id` within `max_depth` hops (the fork's default is 1), each reported once with the edge it
    /// was first found by, in walk order. A node is marked visited before the depth check, so a caller reached by
    /// two edges is not repeated at the boundary (fork #1086), and a node reached again by a shorter path is
    /// expanded again (fork #1974).
    pub fn get_callers(&self, node_id: &str, max_depth: u32) -> Vec<NodeEdge> {
        let mut walk = Walk {
            max_depth,
            result: Vec::new(),
            visited: HashMap::new(),
            reported: HashSet::from([node_id.to_string()]),
        };
        self.callers_step(node_id, 0, &mut walk);
        walk.result
    }

    fn callers_step(&self, node_id: &str, depth: u32, walk: &mut Walk) {
        if !enter_at_depth(&mut walk.visited, node_id, depth) || depth >= walk.max_depth {
            return;
        }
        let incoming = self.reader.incoming_edges(node_id, &CALLER_EDGE_KINDS);
        if incoming.is_empty() {
            return;
        }
        let ids: Vec<String> = incoming.iter().map(|e| e.source.clone()).collect();
        let callers = self.reader.nodes_by_ids(&ids);
        for edge in incoming {
            let Some(caller) = callers.get(&edge.source) else {
                continue;
            };
            if !nearer_than_before(&walk.visited, &caller.id, depth + 1) {
                continue;
            }
            if walk.reported.insert(caller.id.clone()) {
                walk.result.push(NodeEdge {
                    node: caller.clone(),
                    edge,
                });
            }
            self.callers_step(&caller.id, depth + 1, walk);
        }
    }
}
