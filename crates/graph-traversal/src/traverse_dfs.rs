//! `GraphTraverser::traverse_dfs`: depth-first traversal from one node.

use std::collections::{HashMap, HashSet};

use ::shared_model::Node;

use super::adjacent_edges::{adjacent_edges, other_end};
use super::graph_traverser::GraphTraverser;
use super::subgraph::Subgraph;
use super::traversal_options::TraversalOptions;

impl GraphTraverser<'_> {
    /// Depth-first from `start_id` under `opts`, recording the edge each node was first reached by. The node
    /// limit is checked before every add, so one node's fan-out cannot overshoot it (fork #1088). Empty when the
    /// start node does not exist.
    pub fn traverse_dfs(&self, start_id: &str, opts: &TraversalOptions) -> Subgraph {
        let Some(start) = self.reader.node_by_id(start_id) else {
            return Subgraph::default();
        };
        let mut sub = Subgraph {
            roots: vec![start_id.to_string()],
            ..Subgraph::default()
        };
        if opts.include_start {
            sub.insert(start.clone());
        }
        let mut visited = HashSet::new();
        self.dfs_step(&start, 0, opts, &mut sub, &mut visited);
        sub
    }

    fn dfs_step(
        &self,
        node: &Node,
        depth: u32,
        opts: &TraversalOptions,
        sub: &mut Subgraph,
        visited: &mut HashSet<String>,
    ) {
        if visited.contains(&node.id)
            || sub.len() >= opts.limit
            || opts.max_depth.is_some_and(|max| depth >= max)
        {
            return;
        }
        visited.insert(node.id.clone());
        let adjacent = adjacent_edges(self.reader, &node.id, opts.direction, &opts.edge_kinds);
        let want: Vec<String> = adjacent
            .iter()
            .map(|e| other_end(e, &node.id))
            .filter(|id| !visited.contains(*id))
            .map(str::to_string)
            .collect();
        let neighbors = if want.is_empty() {
            HashMap::new()
        } else {
            self.reader.nodes_by_ids(&want)
        };

        for edge in adjacent {
            if sub.len() >= opts.limit {
                break;
            }
            let next_id = other_end(&edge, &node.id);
            if visited.contains(next_id) {
                continue;
            }
            let Some(next) = neighbors.get(next_id).cloned() else {
                continue;
            };
            if !opts.node_kinds.is_empty() && !opts.node_kinds.contains(&next.kind) {
                continue;
            }
            sub.insert(next.clone());
            sub.edges.push(edge);
            self.dfs_step(&next, depth + 1, opts, sub, visited);
        }
    }
}
