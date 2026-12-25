use std::path::Path;

use persistence_kit::SqliteStorage;

use crate::database::base::drop_unreadable_restored_key::drop_unreadable_restored_key;
use crate::database::base::kit_configuration::kit_configuration;
use crate::database::base::kit_open_error::kit_open_error;
use crate::database::base::store_error::StoreError;

pub(crate) fn kit_storage(
    path: &Path,
    busy_timeout_secs: f64,
) -> Result<SqliteStorage, StoreError> {
    let configuration = kit_configuration(path, busy_timeout_secs)?;
    drop_unreadable_restored_key(path, || {
        SqliteStorage::new(configuration).map_err(|err| kit_open_error(err, path))
    })
}
