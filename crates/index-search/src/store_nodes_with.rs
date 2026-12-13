//! `store_nodes_with`: every node a store holds, reporting each file read.

use ::shared::Node;
use ::store::Store;
use ::store::StoreError;

/// Every node in `store`, file by file in path order (`Store::all_files`), each file's nodes in line order
/// (`Store::nodes_by_file`), calling `on_file` once after each file's nodes are read. Returns the first store error.
pub fn store_nodes_with(store: &Store, on_file: &mut dyn FnMut()) -> Result<Vec<Node>, StoreError> {
    let mut nodes = Vec::new();
    for file in store.all_files()? {
        nodes.extend(store.nodes_by_file(&file.path)?);
        on_file();
    }
    Ok(nodes)
}
