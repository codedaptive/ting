use std::path::Path;

use persistence_kit::{SqliteStorage, Storage};

use super::admitted_registry::admitted_registry;
use super::record_rebuild::record_rebuild;
use super::write_transaction::write_transaction;
use crate::database::base::file_error::file_error;
use crate::database::base::kit_error::kit_error;
use crate::database::base::kit_storage::kit_storage;
use crate::database::base::open_writer::WRITER_BUSY_TIMEOUT_SECS;
use crate::location::registry_file_path;
use crate::schema::{registry_schema, REGISTRY_KIT_ID, REGISTRY_SCHEMA_VERSION};
use crate::StoreError;

pub(super) fn open_storage(
    state_dir: &Path,
    rebuilt_at: Option<i64>,
) -> Result<SqliteStorage, StoreError> {
    let path = registry_file_path(state_dir);
    if rebuilt_at.is_some() {
        shared::create_owner_only_dir_all(state_dir).map_err(|error| file_error(state_dir, error))?;
    } else {
        admitted_registry(&path, WRITER_BUSY_TIMEOUT_SECS)?;
    }
    let storage = kit_storage(&path, WRITER_BUSY_TIMEOUT_SECS)?;
    let open = || storage.open(&registry_schema()).map_err(|err| kit_error(err, &path));
    if let Some(now) = rebuilt_at {
        write_transaction(&storage, open, |rows| record_rebuild(rows, now), || {})?;
    } else {
        open()?;
    }
    let found = storage.current_schema_version_for(REGISTRY_KIT_ID).map_err(StoreError::Kit)?;
    if found != REGISTRY_SCHEMA_VERSION {
        return Err(StoreError::SchemaVersion { found, expected: REGISTRY_SCHEMA_VERSION });
    }
    Ok(storage)
}
