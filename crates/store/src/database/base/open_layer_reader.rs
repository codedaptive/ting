use std::path::Path;

use super::kit_reader_storage::kit_reader_storage;
use super::reader_busy_timeout_secs::READER_BUSY_TIMEOUT_SECS;
use super::reader_store::reader_store;
use super::reader_open_error::reader_open_error;
use super::{Store, StoreError};
use crate::location::IdentityName;

impl Store {
    pub(in crate::database) fn open_layer_reader(
        path: &Path,
        overlay: bool,
        name: Option<&IdentityName>,
    ) -> Result<Store, StoreError> {
        let missing = || StoreError::NoIndex {
            path: path.to_path_buf(),
        };
        if !path.is_file() {
            return Err(missing());
        }
        let storage = kit_reader_storage(path, READER_BUSY_TIMEOUT_SECS)
            .map_err(|error| reader_open_error(path, error))?
            .ok_or_else(missing)?;
        reader_store(storage, path, overlay, READER_BUSY_TIMEOUT_SECS, name)
    }
}
