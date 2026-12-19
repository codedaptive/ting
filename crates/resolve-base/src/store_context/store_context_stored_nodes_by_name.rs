use std::sync::Arc;

use super::StoreContext;
use ::shared::Node;

impl StoreContext<'_> {
    pub(super) fn stored_nodes_by_name(&self, name: &str) -> Arc<[Node]> {
        self.memoized("get_nodes_by_name", name, |m| &mut m.nodes_by_name, || {
            if self.known_name(name) == Some(false) {
                return Ok(Arc::from([]));
            }
            self.read("nodes_by_name", || self.store.nodes_by_name(name)).map(Arc::from)
        })
    }
}
