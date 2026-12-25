use std::sync::{Arc, PoisonError};

use super::BuilderService;

impl BuilderService {
    pub fn on_graph_before_seal(&self, hook: Arc<dyn Fn(i64, i64, &str) + Send + Sync>) {
        *self.shared.graph_before_seal.lock().unwrap_or_else(PoisonError::into_inner) = Some(hook);
    }
}
