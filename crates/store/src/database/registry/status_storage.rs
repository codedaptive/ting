use std::path::Path;

use persistence_kit::SqliteStorage;

use super::admitted_registry::admitted_registry;
use crate::database::STATUS_BUSY_TIMEOUT_SECS;
use crate::location::registry_file_path;
use crate::StoreError;

pub(super) fn status_storage(state_dir: &Path) -> Result<SqliteStorage, StoreError> {
    admitted_registry(&registry_file_path(state_dir), STATUS_BUSY_TIMEOUT_SECS)
}
