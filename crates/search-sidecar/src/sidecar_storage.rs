//! `sidecar_storage`: a PersistenceKit SQLite connection on one of the sidecar's files.

use std::path::Path;

use persistence_kit::{
    BackendConfiguration, EstateConfiguration, RowKey, SqliteStorage, SqliteTempStore,
};

use super::sidecar_opening_text::sidecar_not_utf8_text;
use super::sidecar_opening_text::sidecar_opening_text;

/// A 64000 KiB (62.5 MiB) page cache (negative means KiB in SQLite), the fork's value: a larger
/// page cache holds more of the database's pages in memory, so the sidecar rebuild's merge
/// rereads fewer pages from the file.
const SIDECAR_CACHE_SIZE_KIB: i64 = -64000;

/// Temporary tables and sorts stay in memory.
const SIDECAR_TEMP_STORE: SqliteTempStore = SqliteTempStore::Memory;

/// A connection to `path` with SQLite's busy timeout set to `busy_timeout_secs`, a 64000 KiB (62.5 MiB) page cache
/// (negative means KiB in SQLite) and temporary data in memory; otherwise the Kit's default configuration
/// (plaintext, no row cache; the SQLite backend ignores the estate id). The Kit issues the cache-size and temp-store
/// PRAGMAs on every connection it opens from this configuration. It creates a missing file and puts every file it
/// opens in WAL mode: this is the writer's connection; the reader opens through store's `admit_existing`, which never
/// creates a file.
pub fn sidecar_storage(path: &Path, busy_timeout_secs: f64) -> Result<SqliteStorage, String> {
    let text = path.to_str().ok_or_else(|| sidecar_not_utf8_text(path))?;
    let backend = BackendConfiguration::Sqlite {
        path: text.to_string(),
        busy_timeout_secs,
    };
    let configuration = EstateConfiguration::new(RowKey::nil(), backend)
        .with_sqlite_cache_size(SIDECAR_CACHE_SIZE_KIB)
        .with_sqlite_temp_store(SIDECAR_TEMP_STORE);
    SqliteStorage::new(configuration).map_err(|err| sidecar_opening_text(path, err))
}
