use std::path::Path;

use super::{Store, StoreError};

impl Store {
    pub fn open_graph_reader(
        state_dir: &Path,
        identity: &str,
        branch: &str,
    ) -> Result<Store, StoreError> {
        Self::open_graph_reader_with(state_dir, identity, branch, Self::open_reader)
    }
}

use crate::database::stack::{open_graph_layer, StackOpen};
use crate::registry::Registry;

impl Store {
    pub fn open_registered_graph_reader(registry: &Registry, identity: &str) -> Result<Store, StoreError> {
        open_graph_layer(registry, identity, StackOpen::Reader, false)
    }
}
