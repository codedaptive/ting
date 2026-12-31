use std::sync::Arc;

use crate::registry::{LeaseHolder, Registry};

pub(super) struct ViewLease {
    pub(super) registry: Arc<Registry>,
    pub(super) holder: LeaseHolder,
    pub(super) view_id: i64,
}

impl Drop for ViewLease {
    fn drop(&mut self) {
        let _ = self.registry.end_view(&self.holder, self.view_id);
    }
}
