//! `probe_schema`: inspect the store version through PersistenceKit.

use std::path::Path;

use persistence_kit::SqliteStorage;
use persistence_kit::Storage;

use crate::database::kit_configuration;
use crate::database::kit_storage;
use crate::database::READER_BUSY_TIMEOUT_SECS;
use crate::schema::is_older_store_version;
use crate::schema::STORE_KIT_ID;

use super::schema_probe_result::SchemaProbeResult;

/// The Kit uses SQLite's own descriptors, so a live connection's POSIX locks survive this connection's close.
/// The Kit refuses symlinked paths and switches non-WAL SQLite files to WAL, a known difference from the fork.
/// Version 0 means the Kit found no recorded store version (no ledger table, or no row for the store), not proof of
/// no schema; a failed read is an error, which is `Unknown`.
/// Check for an existing file first because the Kit would create a missing one; a concurrent removal after the
/// check can still leave a new file. The probe never deletes the file.
pub(super) fn probe_schema(path: &Path) -> SchemaProbeResult {
    if !path.is_file() {
        return SchemaProbeResult::Unknown;
    }
    match kit_storage(path, READER_BUSY_TIMEOUT_SECS) {
        Err(error) if error.is_not_a_database() => SchemaProbeResult::NotSqlite,
        Err(_) => SchemaProbeResult::Unknown,
        Ok(storage) => match storage.current_schema_version_for(STORE_KIT_ID) {
            Ok(0) => SchemaProbeResult::NoSchema,
            Ok(_) => SchemaProbeResult::Schema,
            Err(_) => SchemaProbeResult::Unknown,
        },
    }
}

impl crate::Store {
    pub fn needs_rebuild(path: &Path) -> bool {
        kit_configuration(path, READER_BUSY_TIMEOUT_SECS)
            .ok()
            .and_then(|configuration| SqliteStorage::admit(configuration).ok().flatten())
            .is_some_and(|storage| {
                storage
                    .current_schema_version_for(STORE_KIT_ID)
                    .is_ok_and(is_older_store_version)
            })
    }
}
