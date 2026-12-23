use std::sync::Arc;

use super::{ContextReads, StoreContext};
use ::shared::Node;

impl<S: ContextReads> StoreContext<'_, S> {
    pub(super) fn stored_nodes_by_lower_name(&self, name: &str) -> Arc<[Node]> {
        let lower = name.to_ascii_lowercase();
        self.memoized("get_nodes_by_lower_name", &lower, |m| &mut m.nodes_by_lower_name, || {
            self.read("nodes_by_lower_name", || self.store.nodes_by_lower_name(&lower)).map(Arc::from)
        })
    }
}
