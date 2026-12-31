use crate::IndexLayer;
use crate::database::base::store_error::StoreError;
use crate::LayerId;
use super::shared_reader::SharedReader;

impl IndexLayer for SharedReader {
    fn layer_id(&self) -> LayerId {
        self.pick().layer_id()
    }

    fn revision(&self) -> Result<u64, StoreError> {
        self.pick().revision()
    }

    fn content_revision(&self) -> Result<u64, StoreError> {
        self.pick().content_revision()
    }

    fn last_indexed_at(&self) -> Result<Option<i64>, StoreError> {
        self.pick().last_indexed_at()
    }
}
