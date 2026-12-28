use std::path::Path;

use persistence_kit::SqliteStorage;

use super::registry_metadata::registry_metadata;
use crate::database::admitted_version;
use crate::schema::{REGISTRY_KIT_ID, REGISTRY_SCHEMA_VERSION};
use crate::StoreError;

pub(super) fn admitted_registry(
    path: &Path,
    busy_timeout_secs: f64,
) -> Result<SqliteStorage, StoreError> {
    let missing = || StoreError::NoIndex { path: path.to_owned() };
    if registry_metadata(path)?.len() == 0 {
        return Err(missing());
    }
    match admitted_version(path, REGISTRY_KIT_ID, busy_timeout_secs)? {
        None | Some((_, 0)) => Err(missing()),
        Some((storage, REGISTRY_SCHEMA_VERSION)) => Ok(storage),
        Some((_, found)) => Err(StoreError::SchemaVersion {
            found,
            expected: REGISTRY_SCHEMA_VERSION,
        }),
    }
}
