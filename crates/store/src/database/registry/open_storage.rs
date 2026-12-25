use std::collections::BTreeMap;
use std::path::Path;

use persistence_kit::TypedValue::Int;
use persistence_kit::{SqliteStorage, Storage};

use super::next_id::next_id;
use super::registry_metadata::registry_metadata;
use crate::database::base::file_error::file_error;
use crate::database::base::in_transaction::in_transaction;
use crate::database::base::kit_admission::kit_admission;
use crate::database::base::kit_error::kit_error;
use crate::database::base::open_writer::WRITER_BUSY_TIMEOUT_SECS;
use crate::database::base::kit_storage::kit_storage;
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
        require_version(&path)?;
    }
    let storage = kit_storage(&path, WRITER_BUSY_TIMEOUT_SECS)?;
    let open = || storage.open(&registry_schema()).map_err(|err| kit_error(err, &path));
    if let Some(now) = rebuilt_at {
        in_transaction(
            &storage,
            || {
                open()?;
                let rows = storage.row_store();
                next_id(rows.as_ref(), "revision")?;
                rows.insert("registry_rebuilds", BTreeMap::from([("rebuilt_at".into(), Int(now))]))
                    .map_err(StoreError::Kit)?;
                Ok(())
            },
            || {},
        )?;
    } else {
        open()?;
    }
    let found = storage.current_schema_version_for(REGISTRY_KIT_ID).map_err(StoreError::Kit)?;
    if found != REGISTRY_SCHEMA_VERSION {
        return Err(StoreError::SchemaVersion { found, expected: REGISTRY_SCHEMA_VERSION });
    }
    Ok(storage)
}

fn require_version(path: &Path) -> Result<(), StoreError> {
    let missing = || StoreError::NoIndex { path: path.to_owned() };
    if registry_metadata(path)?.len() == 0 {
        return Err(missing());
    }
    let storage = kit_admission(path, WRITER_BUSY_TIMEOUT_SECS)?.ok_or_else(missing)?;
    match storage.current_schema_version_for(REGISTRY_KIT_ID).map_err(StoreError::Kit)? {
        0 => Err(missing()),
        REGISTRY_SCHEMA_VERSION => Ok(()),
        found => Err(StoreError::SchemaVersion { found, expected: REGISTRY_SCHEMA_VERSION }),
    }
}
