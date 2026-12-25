use std::path::Path;

use persistence_kit::{SqliteStorage, Storage};

use super::kit_admission::kit_admission;
use super::kit_open_error::kit_open_error;
use super::StoreError;

pub(super) fn kit_reader_storage(
    path: &Path,
    busy_timeout_secs: f64,
) -> Result<Option<SqliteStorage>, StoreError> {
    let Some(admitted) = kit_admission(path, busy_timeout_secs)? else {
        return Ok(None);
    };
    SqliteStorage::new(admitted.configuration().clone())
        .map(Some)
        .map_err(|error| kit_open_error(error, path))
}
