//! `GraphTraverser::find_path`: the shortest path between two nodes.

use std::collections::{HashMap, HashSet, VecDeque};

use ::shared_model::EdgeKind;

use super::graph_traverser::GraphTraverser;
use super::node_edge::PathStep;

impl GraphTraverser<'_> {
    /// The shortest path from `from_id` to `to_id` along outgoing edges of `edge_kinds` (empty: every kind), by
    /// breadth-first search in edge order; `None` when either node is missing or nothing connects them. Each node
    /// is queued at most once (fork #1359), so the first path found to a node is the one kept.
    pub fn find_path(
        &self,
        from_id: &str,
        to_id: &str,
        edge_kinds: &[EdgeKind],
    ) -> Option<Vec<PathStep>> {
        let from = self.reader.node_by_id(from_id)?;
        self.reader.node_by_id(to_id)?;

        let mut visited: HashSet<String> = HashSet::new();
        let mut enqueued: HashSet<String> = HashSet::from([from_id.to_string()]);
        let mut queue: VecDeque<(String, Vec<PathStep>)> = VecDeque::from([(
            from_id.to_string(),
            vec![PathStep {
                node: from,
                edge: None,
            }],
        )]);

        while let Some((node_id, path)) = queue.pop_front() {
            if node_id == to_id {
                return Some(path);
            }
            if !visited.insert(node_id.clone()) {
                continue;
            }
            let outgoing = self.reader.outgoing_edges(&node_id, edge_kinds);
            if outgoing.is_empty() {
                continue;
            }
            let want: Vec<String> = outgoing
                .iter()
                .filter(|e| !visited.contains(&e.target) && !enqueued.contains(&e.target))
                .map(|e| e.target.clone())
                .collect();
            let next_nodes = if want.is_empty() {
                HashMap::new()
            } else {
                self.reader.nodes_by_ids(&want)
            };
            for edge in outgoing {
                if visited.contains(&edge.target) || enqueued.contains(&edge.target) {
                    continue;
                }
                let Some(next) = next_nodes.get(&edge.target) else {
                    continue;
                };
                enqueued.insert(edge.target.clone());
                let mut longer = path.clone();
                let target = edge.target.clone();
                longer.push(PathStep {
                    node: next.clone(),
                    edge: Some(edge),
                });
                queue.push_back((target, longer));
            }
        }
        None
    }
}
