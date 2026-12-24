use std::io::ErrorKind;
use std::path::Path;

use super::probe_schema::probe_schema;
use super::schema_probe_result::SchemaProbeResult;
use super::sidecar_path::sidecar_path;

pub fn is_foreign_store_file(db_path: &Path) -> bool {
    let metadata = match std::fs::symlink_metadata(db_path) {
        Ok(metadata) => metadata,
        Err(error) => return error.kind() != ErrorKind::NotFound,
    };
    if metadata.is_symlink() {
        return false;
    }
    if !metadata.is_file() {
        return true;
    }
    if metadata.len() == 0 {
        return false;
    }
    std::fs::symlink_metadata(sidecar_path(db_path, "-journal")).is_ok()
        || std::fs::symlink_metadata(sidecar_path(db_path, "-wal")).is_ok_and(|wal| wal.len() > 0)
        || probe_schema(db_path) != SchemaProbeResult::Schema
}
