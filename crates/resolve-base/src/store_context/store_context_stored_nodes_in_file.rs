use std::sync::Arc;

use super::StoreContext;
use ::shared::Node;

impl StoreContext<'_> {
    pub(super) fn stored_nodes_in_file(&self, file_path: &str) -> Arc<[Node]> {
        self.memoized("get_nodes_in_file", file_path, |m| &mut m.nodes_in_file, || {
            self.read("nodes_by_file", || self.store.nodes_by_file(file_path)).map(Arc::from)
        })
    }
}
