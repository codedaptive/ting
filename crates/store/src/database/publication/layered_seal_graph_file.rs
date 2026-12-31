use std::path::Path;

use crate::{LayeredStore, StoreError};

impl LayeredStore {
    pub fn seal_graph_file(self, named: &Path) -> Result<(), StoreError> {
        self.overlay.seal_graph_file(named)
    }
}
