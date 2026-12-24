use std::path::Path;

use crate::{LayeredStore, StoreError};

impl LayeredStore {
    pub fn snapshot_graph(&self, dest: &Path) -> Result<(), StoreError> {
        self.overlay.snapshot_graph(dest)
    }
}
