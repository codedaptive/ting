use std::path::Path;
use std::sync::Arc;

use super::layered_store::LayeredStore;
use super::overlay_base::OverlayBase;
use crate::database::{Store, StoreError};

impl LayeredStore {
    pub fn open_status_reader(
        overlay_path: &Path,
        base: impl Into<Arc<dyn OverlayBase>>,
    ) -> Result<LayeredStore, StoreError> {
        let base = base.into();
        Ok(LayeredStore::new(
            Store::open_status_layer(overlay_path, true)?,
            base,
        ))
    }
}
