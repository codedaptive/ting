use std::collections::HashMap;
use std::fs::Metadata;
use std::path::Path;
use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::OnceLock;
use std::time::SystemTime;

use super::probe_schema::probe_schema;
use super::schema_probe_result::SchemaProbeResult;
use super::sidecar_path::sidecar_path;

const SQLITE_HEADER_SIZE: u64 = 100;
type FileStamp = (SystemTime, u64);
type MemoKey = (FileStamp, Option<FileStamp>);
type Cache = HashMap<PathBuf, (MemoKey, bool)>;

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
    static CACHE: OnceLock<Mutex<Cache>> = OnceLock::new();
    let mut cache = CACHE
        .get_or_init(Mutex::default)
        .lock()
        .unwrap_or_else(|poison| poison.into_inner());
    if let Some(&(cached, initialized)) = cache.get(path) {
        if cached == key {
            return initialized;
        }
    }
    let initialized = inspect();
    cache.insert(path.to_path_buf(), (key, initialized));
    initialized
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
