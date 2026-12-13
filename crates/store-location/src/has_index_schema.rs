//! `has_index_schema`: gate and memoize the schema probe by database path, mtime and size.

use std::collections::HashMap;
use std::fs::Metadata;
use std::path::Path;
use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::OnceLock;
use std::time::SystemTime;

use super::probe_schema::probe_schema;
use super::schema_probe_result::SchemaProbeResult;

// SQLite's file header is 100 bytes; a shorter file cannot hold the store version.
const SQLITE_HEADER_SIZE: u64 = 100;
type Cache = HashMap<PathBuf, (SystemTime, u64, bool)>;

/// Reject nonfiles and short files before the Kit reads the store version. A nonzero version or an unknown
/// inspection counts as initialized; NOTADB or version 0 (including a failed read) does not. The probe may
/// switch a SQLite file to WAL, but never deletes it.
pub(super) fn has_index_schema(path: &Path, metadata: &Metadata) -> bool {
    if !metadata.is_file() || metadata.len() < SQLITE_HEADER_SIZE {
        return false;
    }
    let inspect = || matches!(probe_schema(path), SchemaProbeResult::Schema | SchemaProbeResult::Unknown);
    let Ok(modified) = metadata.modified() else {
        // Without an mtime a future change cannot be detected, so do not memoize this inspection.
        return inspect();
    };
    static CACHE: OnceLock<Mutex<Cache>> = OnceLock::new();
    let mut cache = CACHE.get_or_init(Mutex::default).lock().unwrap_or_else(|poison| poison.into_inner());
    if let Some(&(mtime, size, initialized)) = cache.get(path) {
        if mtime == modified && size == metadata.len() {
            return initialized;
        }
    }
    let initialized = inspect();
    cache.insert(path.to_path_buf(), (modified, metadata.len(), initialized));
    initialized
}
