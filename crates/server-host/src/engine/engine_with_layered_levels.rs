use super::Engine;
use std::path::Path;
use std::sync::Arc;

impl Engine {
    pub fn with_layered_levels(mut self, levels: Arc<dyn Fn(&Path) -> usize + Send + Sync>) -> Self {
        self.layered_levels = levels;
        self
    }
}
