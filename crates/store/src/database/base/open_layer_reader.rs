use std::path::Path;

use super::kit_storage::kit_storage;
use super::reader_busy_timeout_secs::READER_BUSY_TIMEOUT_SECS;
use super::reader_store::reader_store;
use super::reader_open_error::reader_open_error;
use super::{Store, StoreError};

impl Store {
    pub(in crate::database) fn open_layer_reader(
        path: &Path,
        overlay: bool,
    ) -> Result<Store, StoreError> {
        if !path.is_file() {
            return Err(StoreError::NoIndex {
                path: path.to_path_buf(),
            });
        }
        let storage = kit_storage(path, READER_BUSY_TIMEOUT_SECS)
            .map_err(|error| reader_open_error(path, error))?;
        reader_store(storage, path, overlay, READER_BUSY_TIMEOUT_SECS)
    }
}
