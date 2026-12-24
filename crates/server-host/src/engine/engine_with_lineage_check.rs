use super::Engine;
use std::path::Path;
use std::sync::Arc;

impl Engine {
    pub fn with_lineage_check(mut self, check: Arc<dyn Fn(&Path) -> Option<usize> + Send + Sync>) -> Self {
        self.lineage_over = Some(check);
        self
    }
}
