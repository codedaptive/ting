use std::sync::atomic::Ordering;

use super::{ContextReads, StoreContext};

impl<S: ContextReads> StoreContext<'_, S> {
    pub fn forget_supertypes<'n>(&self, node_ids: impl IntoIterator<Item = &'n str>) {
        if let Ok(mut memo) = self.memo.lock() {
            for id in node_ids {
                memo.supertype_nodes.remove(id);
                memo.supertype_names.remove(id);
            }
        }
        self.supertype_generation.fetch_add(1, Ordering::Relaxed);
    }
}
