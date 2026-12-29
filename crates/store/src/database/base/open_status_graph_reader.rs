use std::path::Path;

use super::{Store, StoreError};

impl Store {
    pub fn open_status_graph_reader(
        state_dir: &Path,
        identity: &str,
        branch: &str,
    ) -> Result<Store, StoreError> {
        Self::open_graph_reader_with(state_dir, identity, branch, Self::open_status_reader)
    }
}
