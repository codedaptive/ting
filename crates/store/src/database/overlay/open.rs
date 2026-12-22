use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use super::layered_store::LayeredStore;
use super::overlay_base::OverlayBase;
use crate::database::base::open_writer::WRITER_BUSY_TIMEOUT_SECS;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;

impl LayeredStore {
    pub fn open(
        overlay_path: &Path,
        base: impl Into<Arc<dyn OverlayBase>>,
    ) -> Result<LayeredStore, StoreError> {
        let base = base.into();
        if !overlay_path.is_file() {
            return Err(StoreError::NoIndex {
                path: overlay_path.to_path_buf(),
            });
        }
        let overlay = Store::open_layer_writer(
            overlay_path,
            Duration::from_secs_f64(WRITER_BUSY_TIMEOUT_SECS),
            true,
        )?;
        Ok(LayeredStore::new(overlay, base))
    }
}
