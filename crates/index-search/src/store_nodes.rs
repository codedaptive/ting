//! `store_nodes`: every node a store holds, for the search sidecar's rebuild and compaction.

use crate::store_nodes_with::store_nodes_with;
use shared_model::Node;
use graph_api::IndexRead;
use graph_data::GraphError;

/// Every node in `store`, file by file in path order (`Store::all_files`), each file's nodes in line order
/// (`Store::nodes_by_file`): what the sidecar's `rebuild_with_progress` (`rebuild_search_nodes`, which reads with
/// `store_nodes_with`) and its compaction take. Returns the first store error.
pub fn store_nodes(store: &dyn IndexRead) -> Result<Vec<Node>, GraphError> {
    store_nodes_with(store, &mut || {})
}
