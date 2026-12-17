//! `GraphTraverser::traverse_bfs`: breadth-first traversal from one node.

use std::collections::{HashMap, HashSet, VecDeque};

use ::shared_model::Edge;
use ::shared_model::EdgeKind;
use ::shared_model::Node;

use super::adjacent_edges::{adjacent_edges, other_end};
use super::graph_traverser::GraphTraverser;
use super::subgraph::Subgraph;
use super::traversal_options::TraversalOptions;

/// Structural edges first, so the walk finds a symbol's insides before fanning out to its references.
fn priority(edge: &Edge) -> u8 {
    match edge.kind {
        EdgeKind::Contains => 0,
        EdgeKind::Calls => 1,
        _ => 2,
    }
}

type EdgeKey = (String, String, EdgeKind, Option<u32>, Option<u32>);

impl GraphTraverser<'_> {
    /// Breadth-first from `start_id` under `opts`. Each node is queued once (an `enqueued` set kept apart from
    /// `visited`, which is set on dequeue), and every distinct edge between kept nodes is recorded on the adjacency
    /// scan, so parallel edges to one target all survive (fork #1090); a `Both` walk meets an edge from either end
    /// and records it once. The node limit is checked on every add, not only per level (fork #1087). Empty when
    /// the start node does not exist.
    pub fn traverse_bfs(&self, start_id: &str, opts: &TraversalOptions) -> Subgraph {
        let Some(start) = self.reader.node_by_id(start_id) else {
            return Subgraph::default();
        };
        let mut sub = Subgraph {
            roots: vec![start_id.to_string()],
            ..Subgraph::default()
        };
        let mut visited: HashSet<String> = HashSet::new();
        let mut enqueued: HashSet<String> = HashSet::from([start.id.clone()]);
        let mut seen_edges: HashSet<EdgeKey> = HashSet::new();
        if opts.include_start {
            sub.insert(start.clone());
        }
        let mut queue: VecDeque<(Node, u32)> = VecDeque::from([(start, 0)]);

        while sub.len() < opts.limit {
            let Some((node, depth)) = queue.pop_front() else {
                break;
            };
            if !visited.insert(node.id.clone()) {
                continue;
            }
            if opts.max_depth.is_some_and(|max| depth >= max) {
                continue;
            }
            let mut adjacent =
                adjacent_edges(self.reader, &node.id, opts.direction, &opts.edge_kinds);
            adjacent.sort_by_key(priority);

            let want: Vec<String> = adjacent
                .iter()
                .map(|e| other_end(e, &node.id))
                .filter(|id| !visited.contains(*id) && !enqueued.contains(*id))
                .map(str::to_string)
                .collect();
            let neighbors = if want.is_empty() {
                HashMap::new()
            } else {
                self.reader.nodes_by_ids(&want)
            };

            for edge in adjacent {
                let next_id = other_end(&edge, &node.id).to_string();
                let Some(next) = neighbors
                    .get(&next_id)
                    .or_else(|| sub.get(&next_id))
                    .cloned()
                else {
                    continue;
                };
                if !opts.node_kinds.is_empty() && !opts.node_kinds.contains(&next.kind) {
                    continue;
                }
                if !visited.contains(&next_id) && !enqueued.contains(&next_id) {
                    if sub.len() >= opts.limit {
                        continue;
                    }
                    enqueued.insert(next_id);
                    sub.insert(next.clone());
                    queue.push_back((next, depth + 1));
                }
                let key = (
                    edge.source.clone(),
                    edge.target.clone(),
                    edge.kind,
                    edge.line,
                    edge.column,
                );
                if seen_edges.insert(key) {
                    sub.edges.push(edge);
                }
            }
        }
        sub
    }
}
