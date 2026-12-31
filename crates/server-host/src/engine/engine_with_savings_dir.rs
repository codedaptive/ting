use super::Engine;
use std::path::PathBuf;

impl Engine {
    pub fn with_savings_dir(mut self, dir: PathBuf) -> Engine {
        self.savings_dir = Some(dir);
        self
    }
}
