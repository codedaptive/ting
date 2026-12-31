use std::path::Path;
use std::sync::Arc;

use super::layered_store::LayeredStore;
use super::open_graph_reader_with::open_graph_reader_with;
use super::overlay_base::OverlayBase;
use crate::database::base::StoreError;

impl LayeredStore {
    pub fn open_graph_reader(
        state_dir: &Path,
        identity: &str,
        branch: &str,
        base: impl Into<Arc<dyn OverlayBase>>,
    ) -> Result<LayeredStore, StoreError> {
        open_graph_reader_with(state_dir, identity, branch, |path| {
            Self::open_reader(path, base)
        })
    }
}

use crate::database::stack::{open_graph_layer, StackOpen};
use crate::registry::Registry;

impl LayeredStore {
    pub fn open_registered_graph_reader(
        registry: &Registry,
        identity: &str,
        base: impl Into<Arc<dyn OverlayBase>>,
    ) -> Result<LayeredStore, StoreError> {
        let overlay = open_graph_layer(registry, identity, StackOpen::Reader, true)?;
        Ok(LayeredStore::new(overlay, base.into()))
    }
}
