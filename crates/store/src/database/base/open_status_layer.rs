use std::path::Path;

use super::reader_store::reader_store;
use super::reader_open_error::reader_open_error;
use super::{Store, StoreError};
use persistence_kit::SqliteStorage;

use super::kit_configuration::kit_configuration;
use super::kit_open_error::kit_open_error;

const STATUS_READER_BUSY_TIMEOUT_SECS: f64 = 0.25;

impl Store {
    pub(in crate::database) fn open_status_layer(
        path: &Path,
        overlay: bool,
    ) -> Result<Store, StoreError> {
        let missing = || StoreError::NoIndex {
            path: path.to_path_buf(),
        };
        if !path.is_file() {
            return Err(missing());
        }
        let configuration = kit_configuration(path, STATUS_READER_BUSY_TIMEOUT_SECS)?;
        let storage = SqliteStorage::admit(configuration)
            .map_err(|error| reader_open_error(path, kit_open_error(error, path)))?
            .ok_or_else(missing)?;
        reader_store(storage, path, overlay, STATUS_READER_BUSY_TIMEOUT_SECS)
    }
}
