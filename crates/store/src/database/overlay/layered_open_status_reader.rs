use std::path::Path;

use super::layered_store::LayeredStore;
use super::overlay_base::OverlayBase;
use crate::database::{Store, StoreError};

impl LayeredStore {
    pub fn open_status_reader(
        overlay_path: &Path,
        base: Box<dyn OverlayBase>,
    ) -> Result<LayeredStore, StoreError> {
        Ok(LayeredStore::new(
            Store::open_status_layer(overlay_path, true)?,
            base,
        ))
    }
}
