//! `Subgraph`: the nodes and edges a traversal collected.

use std::collections::HashMap;

use ::shared_model::Edge;
use ::shared_model::Node;

/// What a traversal returns: nodes unique by id in the order first collected (the fork's `Map<string, Node>`),
/// the edges in the order collected, and the start ids.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Subgraph {
    pub(super) nodes: Vec<Node>,
    pub(super) index: HashMap<String, usize>,
    /// Edges collected, in order.
    pub edges: Vec<Edge>,
    /// The ids the traversal started from; empty when the start node does not exist.
    pub roots: Vec<String>,
}

impl Subgraph {
    /// Whether a node with this id was collected.
    pub fn contains(&self, id: &str) -> bool {
        self.index.contains_key(id)
    }

    /// The node with this id.
    pub fn get(&self, id: &str) -> Option<&Node> {
        self.index.get(id).map(|&at| &self.nodes[at])
    }

    /// Add `node`, or replace the node with its id where it already stands (a JavaScript `Map.set`).
    pub fn insert(&mut self, node: Node) {
        match self.index.get(&node.id) {
            Some(&at) => self.nodes[at] = node,
            None => {
                self.index.insert(node.id.clone(), self.nodes.len());
                self.nodes.push(node);
            }
        }
    }

    /// Whether no node was collected.
    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    /// Number of nodes.
    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    /// The nodes, in the order first collected.
    pub fn nodes(&self) -> &[Node] {
        &self.nodes
    }
}
