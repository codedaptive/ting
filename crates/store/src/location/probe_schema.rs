use std::path::Path;

use persistence_kit::Storage;

use crate::database::kit_admission;
use crate::database::READER_BUSY_TIMEOUT_SECS;
use crate::schema::is_older_store_version;
use crate::schema::STORE_KIT_ID;

use super::schema_probe_result::SchemaProbeResult;

pub(super) fn probe_schema(path: &Path) -> SchemaProbeResult {
    if !path.is_file() {
        return SchemaProbeResult::Unknown;
    }
    match kit_admission(path, READER_BUSY_TIMEOUT_SECS) {
        Err(error) if error.is_not_a_database() => SchemaProbeResult::NotSqlite,
        Err(_) | Ok(None) => SchemaProbeResult::Unknown,
        Ok(Some(storage)) => match storage.current_schema_version_for(STORE_KIT_ID) {
            Ok(0) => SchemaProbeResult::NoSchema,
            Ok(_) => SchemaProbeResult::Schema,
            Err(_) => SchemaProbeResult::Unknown,
        },
    }
}

impl crate::Store {
    pub fn needs_rebuild(path: &Path) -> bool {
        kit_admission(path, READER_BUSY_TIMEOUT_SECS)
            .ok()
            .flatten()
            .is_some_and(|storage| {
                storage
                    .current_schema_version_for(STORE_KIT_ID)
                    .is_ok_and(is_older_store_version)
            })
    }
}
