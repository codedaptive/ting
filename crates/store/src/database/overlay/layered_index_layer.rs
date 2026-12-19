use super::latest_indexed_outside::LatestIndexedOutside;
use super::layered_store::LayeredStore;
use crate::database::base::store_error::StoreError;
use crate::database::layered::{IndexLayer, LayerId};

impl IndexLayer for LayeredStore {
    fn layer_id(&self) -> LayerId {
        LayerId::new(self.overlay.path())
    }

    fn revision(&self) -> Result<u64, StoreError> {
        self.require_current_pin()?;
        self.overlay.revision()
    }

    fn content_revision(&self) -> Result<u64, StoreError> {
        self.require_current_pin()?;
        self.overlay.content_revision()
    }

    fn last_indexed_at(&self) -> Result<Option<i64>, StoreError> {
        self.latest_indexed_at_outside(&|_| false)
    }
}
