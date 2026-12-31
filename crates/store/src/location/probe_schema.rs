use std::path::Path;

use crate::database::admitted_version;
use crate::database::READER_BUSY_TIMEOUT_SECS;
use crate::schema::STORE_KIT_ID;

use super::schema_probe_result::SchemaProbeResult;

pub(super) fn probe_schema(path: &Path) -> SchemaProbeResult {
    if !path.is_file() {
        return SchemaProbeResult::Unknown;
    }
    match admitted_version(path, STORE_KIT_ID, READER_BUSY_TIMEOUT_SECS) {
        Err(error) if error.is_not_a_database() => SchemaProbeResult::NotSqlite,
        Err(_) | Ok(None) => SchemaProbeResult::Unknown,
        Ok(Some((_, 0))) => SchemaProbeResult::NoSchema,
        Ok(Some(_)) => SchemaProbeResult::Schema,
    }
}

impl crate::Store {
    pub fn needs_rebuild(path: &Path) -> bool {
        admitted_version(path, STORE_KIT_ID, READER_BUSY_TIMEOUT_SECS)
            .ok()
            .flatten()
            .is_some_and(|(_, version)| version > 0 && crate::database::require_store_schema_version(version).is_err())
    }
}
