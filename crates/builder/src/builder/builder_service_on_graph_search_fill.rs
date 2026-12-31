use std::sync::{Arc, PoisonError};

use super::BuilderService;
use ::store::Store;

impl BuilderService {
    pub fn on_graph_search_fill(&self, hook: Arc<dyn Fn(&Store) -> Result<(), String> + Send + Sync>) {
        *self.shared.graph_search_fill.lock().unwrap_or_else(PoisonError::into_inner) = Some(hook);
    }
}
