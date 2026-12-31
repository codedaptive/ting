//! `Store::content_revision`: the change stamp that moves only when a commit changed index rows.

use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::layered::IndexLayer;
use crate::database::search::content_revision_key::CONTENT_REVISION_KEY;
use crate::database::search::read_counter::read_counter;

impl Store {
    pub fn content_revision(&self) -> Result<u64, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return IndexLayer::content_revision(layer);
        }
        Ok(read_counter(self.rows().as_ref(), CONTENT_REVISION_KEY)?.unwrap_or(0))
    }
}
