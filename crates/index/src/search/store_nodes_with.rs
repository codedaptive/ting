use ::shared::Node;
use ::store::Store;
use ::store::StoreError;

pub(crate) fn store_nodes_with(store: &Store, on_file: &mut dyn FnMut()) -> Result<Vec<Node>, StoreError> {
    let mut nodes = Vec::new();
    for path in store.held_paths()? {
        nodes.extend(store.nodes_by_file(&path)?);
        on_file();
    }
    Ok(nodes)
}
