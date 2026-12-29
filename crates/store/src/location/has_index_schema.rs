use std::fs::Metadata;
use std::path::Path;

use super::probe_schema::probe_schema;
use super::schema_memo::{self, MemoKey};
use super::schema_probe_result::SchemaProbeResult;
use super::sidecar_path::sidecar_path;

pub(super) const SQLITE_HEADER_SIZE: u64 = 100;
pub(super) fn has_index_schema(path: &Path, metadata: &Metadata) -> bool {
    if !metadata.is_file() || metadata.len() < SQLITE_HEADER_SIZE {
        return false;
    }
    let inspect = || {
        matches!(
            probe_schema(path),
            SchemaProbeResult::Schema | SchemaProbeResult::Unknown
        )
    };
    let Some(key) = memo_key(path, metadata) else {
        return inspect();
    };
    schema_memo::memoized(path, key, inspect)
}

fn memo_key(path: &Path, metadata: &Metadata) -> Option<MemoKey> {
    let main = (metadata.modified().ok()?, metadata.len());
    let wal = match std::fs::metadata(sidecar_path(path, "-wal")) {
        Ok(wal) => Some((wal.modified().ok()?, wal.len())),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
        Err(_) => return None,
    };
    Some((main, wal))
}
