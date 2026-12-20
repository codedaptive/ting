use super::layered_store::LayeredStore;
use crate::database::base::store_error::StoreError;
use crate::database::layered::LayerId;
use crate::schema::{BASE_CONTENT_EPOCH_KEY, CONTENT_EPOCH_KEY};

impl LayeredStore {
    pub(in crate::database) fn require_current_pin(&self) -> Result<(), StoreError> {
        let pinned = self.base_pin()?;
        let base = self.base.content_revision()?;
        if pinned == Some(base)
            && self.overlay.metadata(BASE_CONTENT_EPOCH_KEY)? == self.base.metadata(CONTENT_EPOCH_KEY)?
        {
            Ok(())
        } else {
            Err(StoreError::StaleLayer { layer: LayerId::new(self.overlay.path()), pinned, base })
        }
    }
}
