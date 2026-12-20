use super::layered_store::LayeredStore;
use crate::database::base::store_error::StoreError;
use crate::database::layered::MetadataWrites;
use crate::schema::{BASE_CONTENT_EPOCH_KEY, BASE_CONTENT_REVISION_KEY};

impl MetadataWrites for LayeredStore {
    fn set_metadata(&self, key: &str, value: &str, updated_at: i64) -> Result<(), StoreError> {
        if matches!(key, BASE_CONTENT_REVISION_KEY | BASE_CONTENT_EPOCH_KEY) {
            return Err(StoreError::PinBySetMetadata);
        }
        self.overlay.set_metadata(key, value, updated_at)
    }
}
