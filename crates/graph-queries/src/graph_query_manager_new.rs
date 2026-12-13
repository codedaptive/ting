//! `GraphQueryManager::new`.

use graph_reader::GraphReader;
use graph_traversal::GraphTraverser;

use super::graph_query_manager::GraphQueryManager;

impl<'a> GraphQueryManager<'a> {
    /// A query manager over `reader`.
    pub fn new(reader: &'a dyn GraphReader) -> GraphQueryManager<'a> {
        GraphQueryManager {
            reader,
            traverser: GraphTraverser::new(reader),
        }
    }
}
