use persistence_kit::StoragePredicate;

use super::layered_store::LayeredStore;
use crate::database::base::store_error::StoreError;
use crate::database::writes::check_removed_metadata::check_removed_metadata;
use crate::database::writes::delete_metadata::delete_metadata;
use crate::schema::{BASE_CONTENT_EPOCH_KEY, BASE_CONTENT_REVISION_KEY, OVERLAY_TABLES};

impl LayeredStore {
    pub fn clear_overlay_removing(&self, removed: &[&str]) -> Result<(), StoreError> {
        check_removed_metadata(&[], removed)?;
        self.layer_transaction(|rows| {
            for table in OVERLAY_TABLES {
                rows.delete(table, &StoragePredicate::IsTrue)
                    .map_err(StoreError::Kit)?;
            }
            delete_metadata(rows, BASE_CONTENT_REVISION_KEY)?;
            delete_metadata(rows, BASE_CONTENT_EPOCH_KEY)?;
            for key in removed {
                delete_metadata(rows, key)?;
            }
            Ok(())
        })
    }
}
