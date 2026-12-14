//! `InMemoryGraph`: a `GraphReader` over nodes, edges and files held in memory, for tests.

use shared_model::Edge;
use shared_model::FileRecord;
use shared_model::Node;

/// A graph held in memory. Nodes are unique by id (a later node replaces an earlier one, as the fork's
/// `INSERT OR REPLACE` does) and edges by source, target, kind, line and column (a repeat is dropped, as the fork's
/// unique index does). Its `GraphReader` reads give the fork's SQL orders.
#[derive(Debug, Clone, Default)]
pub struct InMemoryGraph {
    pub(super) nodes: Vec<Node>,
    pub(super) edges: Vec<Edge>,
    pub(super) files: Vec<FileRecord>,
}
