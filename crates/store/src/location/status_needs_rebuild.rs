use std::path::Path;

use crate::database::StoreError;
use crate::schema::is_older_store_version;

use super::status_probe_schema::status_probe_schema;

impl crate::Store {
    pub fn status_needs_rebuild(path: &Path) -> Result<bool, StoreError> {
        match status_probe_schema(path) {
            Err(error) if error.is_busy() => Err(error),
            version => Ok(version.ok().flatten().is_some_and(is_older_store_version)),
        }
    }
}
