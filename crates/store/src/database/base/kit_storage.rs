use std::path::Path;

use persistence_kit::SqliteStorage;

use crate::database::base::kit_configuration::kit_configuration;
use crate::database::base::kit_open_error::kit_open_error;
use crate::database::base::store_error::StoreError;

pub(crate) fn kit_storage(
    path: &Path,
    busy_timeout_secs: f64,
) -> Result<SqliteStorage, StoreError> {
    SqliteStorage::new(kit_configuration(path, busy_timeout_secs)?)
        .map_err(|err| kit_open_error(err, path))
}
