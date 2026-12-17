//! A definition group and its ordered, deduplicated traversal results.

use ::shared::Edge;
use ::shared::Node;
use std::collections::HashSet;

#[derive(Default)]
pub(super) struct CollectedDefinition {
    pub group: Vec<Node>,
    pub nodes: Vec<Node>,
    pub edges: Vec<Edge>,
    /// Neighbour IDs marked recursive by any call-site row in this collection.
    pub recursive: HashSet<String>,
    /// Impact entry IDs reached only through uncertain edges (SPEC-ting-server rule 49).
    pub uncertain: HashSet<String>,
    /// Impact entries in test files (rule 68).
    pub tests: HashSet<String>,
}
