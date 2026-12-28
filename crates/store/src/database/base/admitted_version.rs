use std::path::Path;

use persistence_kit::{SqliteStorage, Storage};

use super::kit_admission::kit_admission;
use super::StoreError;

pub(crate) fn admitted_version(
    path: &Path,
    kit_id: &str,
    busy_timeout_secs: f64,
) -> Result<Option<(SqliteStorage, i32)>, StoreError> {
    let Some(storage) = kit_admission(path, busy_timeout_secs)? else {
        return Ok(None);
    };
    let version = storage
        .current_schema_version_for(kit_id)
        .map_err(StoreError::Kit)?;
    Ok(Some((storage, version)))
}
