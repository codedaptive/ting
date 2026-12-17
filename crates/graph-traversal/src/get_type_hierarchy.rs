//! `GraphTraverser::get_type_hierarchy`: a type's supertypes and subtypes as a subgraph.

use std::collections::HashSet;

use ::shared_model::EdgeKind;

use super::graph_traverser::GraphTraverser;
use super::subgraph::Subgraph;

const HIERARCHY: [EdgeKind; 2] = [EdgeKind::Extends, EdgeKind::Implements];

#[derive(Clone, Copy)]
enum Way {
    Up,
    Down,
}

impl GraphTraverser<'_> {
    /// The focus, every type it extends or implements (recursively), then every type that extends or implements
    /// it, with those edges. Each direction keeps its own visited set: a shared one made the downward walk stop at
    /// the focus the upward walk had already marked, so no type had subtypes (fork #2833). Empty when the node does
    /// not exist.
    pub fn get_type_hierarchy(&self, node_id: &str) -> Subgraph {
        let Some(focal) = self.reader.node_by_id(node_id) else {
            return Subgraph::default();
        };
        let mut sub = Subgraph {
            roots: vec![node_id.to_string()],
            ..Subgraph::default()
        };
        sub.insert(focal);
        self.hierarchy_step(node_id, Way::Up, &mut sub, &mut HashSet::new());
        self.hierarchy_step(node_id, Way::Down, &mut sub, &mut HashSet::new());
        sub
    }

    fn hierarchy_step(
        &self,
        node_id: &str,
        way: Way,
        sub: &mut Subgraph,
        visited: &mut HashSet<String>,
    ) {
        if !visited.insert(node_id.to_string()) {
            return;
        }
        let edges = match way {
            Way::Up => self.reader.outgoing_edges(node_id, &HIERARCHY),
            Way::Down => self.reader.incoming_edges(node_id, &HIERARCHY),
        };
        if edges.is_empty() {
            return;
        }
        let far = |e: &::shared_model::Edge| match way {
            Way::Up => e.target.clone(),
            Way::Down => e.source.clone(),
        };
        let ids: Vec<String> = edges.iter().map(far).collect();
        let found = self.reader.nodes_by_ids(&ids);
        for edge in edges {
            let Some(next) = found.get(&far(&edge)) else {
                continue;
            };
            if sub.contains(&next.id) {
                continue;
            }
            let next_id = next.id.clone();
            sub.insert(next.clone());
            sub.edges.push(edge);
            self.hierarchy_step(&next_id, way, sub, visited);
        }
    }
}
