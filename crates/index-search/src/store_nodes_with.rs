//! `store_nodes_with`: every node a store holds, reporting each file read.

use shared_model::Node;
use graph_api::IndexRead;
use graph_data::GraphError;

/// Every node in `store`, file by file in path order (`Store::all_files`), each file's nodes in line order
/// (`Store::nodes_by_file`), calling `on_file` once after each file's nodes are read. Returns the first store error.
pub fn store_nodes_with(store: &dyn IndexRead, on_file: &mut dyn FnMut()) -> Result<Vec<Node>, GraphError> {
    let mut nodes = Vec::new();
    for file in store.all_files()? {
        nodes.extend(store.nodes_by_file(&file.path)?);
        on_file();
    }
    Ok(nodes)
}
