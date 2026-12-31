use std::sync::Arc;

use super::{ContextReads, StoreContext};
use ::shared::Node;

impl<S: ContextReads> StoreContext<'_, S> {
    pub(super) fn stored_nodes_by_name(&self, name: &str) -> Arc<[Node]> {
        self.memoized("get_nodes_by_name", name, |m| &mut m.nodes_by_name, || {
            if self.known_name(name) == Some(false) {
                return Ok(Arc::from([]));
            }
            let nodes = self.read("nodes_by_name", || self.store.nodes_by_name(name))?;
            if nodes.is_empty() {
                self.note_name_miss();
            }
            Ok(Arc::from(nodes))
        })
    }
}
