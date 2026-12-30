use std::path::Path;

use persistence_kit::Storage;

use crate::database::base::require_store_schema_version::require_store_schema_version;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::kit_admission;
use crate::database::search::read_counter::read_counter;
use crate::database::READER_BUSY_TIMEOUT_SECS;
use crate::schema::{STORE_KIT_ID, WRITE_COUNT_KEY};

impl Store {
    pub fn layer_write_count(path: &Path) -> Result<u64, StoreError> {
        let Some(storage) = kit_admission(path, READER_BUSY_TIMEOUT_SECS)? else {
            return Err(StoreError::NoIndex {
                path: path.to_path_buf(),
            });
        };
        require_store_schema_version(
            storage
                .current_schema_version_for(STORE_KIT_ID)
                .map_err(StoreError::Kit)?,
        )?;
        Ok(read_counter(storage.row_store().as_ref(), WRITE_COUNT_KEY)?.unwrap_or(0))
    }
}
