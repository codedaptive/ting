use std::sync::{Arc, PoisonError};

use super::BuilderService;

impl BuilderService {
    pub fn on_graph_before_publish(&self, hook: Arc<dyn Fn() + Send + Sync>) {
        *self.shared.graph_before_publish.lock().unwrap_or_else(PoisonError::into_inner) = Some(hook);
    }
}
