//! A definition group and its ordered, deduplicated traversal results.

use ::shared_model::Edge;
use ::shared_model::Node;
use std::collections::HashSet;

#[derive(Default)]
pub struct CollectedDefinition {
    pub group: Vec<Node>,
    pub nodes: Vec<Node>,
    pub edges: Vec<Edge>,
    /// Neighbour IDs marked recursive by any call-site row in this collection.
    pub recursive: HashSet<String>,
    /// Impact entry IDs reached only through uncertain edges (SPEC-ting-server rule 49).
    pub uncertain: HashSet<String>,
}
