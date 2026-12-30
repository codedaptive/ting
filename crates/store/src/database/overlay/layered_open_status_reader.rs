use std::path::Path;
use std::sync::Arc;

use super::layered_store::LayeredStore;
use super::overlay_base::OverlayBase;
use crate::database::stack::{open_stack_layer, StackLayer, StackOpen};
use crate::database::StoreError;

impl LayeredStore {
    pub fn open_status_reader(
        overlay_path: &Path,
        base: impl Into<Arc<dyn OverlayBase>>,
    ) -> Result<LayeredStore, StoreError> {
        let layer = StackLayer::Plain(overlay_path.to_path_buf());
        let overlay = open_stack_layer(None, &layer, StackOpen::Status, true)?;
        Ok(LayeredStore::new(overlay, base.into()))
    }
}
