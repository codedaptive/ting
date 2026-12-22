use std::path::Path;
use std::sync::Arc;

use super::layered_store::LayeredStore;
use super::overlay_base::OverlayBase;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;

impl LayeredStore {
    pub fn open_reader(
        overlay_path: &Path,
        base: impl Into<Arc<dyn OverlayBase>>,
    ) -> Result<LayeredStore, StoreError> {
        let base = base.into();
        let overlay = Store::open_layer_reader(overlay_path, true)?;
        Ok(LayeredStore::new(overlay, base))
    }
}
