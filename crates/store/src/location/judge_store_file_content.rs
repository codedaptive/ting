use std::io::ErrorKind;
use std::path::Path;

use super::probe_schema::probe_schema;
use super::schema_probe_result::SchemaProbeResult;
use super::StoreFileVerdict;

pub fn judge_store_file_content(path: &Path) -> StoreFileVerdict {
    let metadata = match std::fs::symlink_metadata(path) {
        Ok(metadata) if metadata.is_symlink() => return StoreFileVerdict::Missing,
        Ok(metadata) => metadata,
        Err(error) if error.kind() == ErrorKind::NotFound => return StoreFileVerdict::Missing,
        Err(_) => return StoreFileVerdict::Unknown,
    };
    if !metadata.is_file() {
        return StoreFileVerdict::Foreign;
    }
    if metadata.len() == 0 {
        return StoreFileVerdict::Ting;
    }
    match probe_schema(path) {
        SchemaProbeResult::Schema => StoreFileVerdict::Ting,
        SchemaProbeResult::NoSchema | SchemaProbeResult::NotSqlite => StoreFileVerdict::Foreign,
        SchemaProbeResult::Unknown => StoreFileVerdict::Unknown,
    }
}
