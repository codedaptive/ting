//! `kit_storage`: a PersistenceKit SQLite connection on the index file.

use std::path::Path;

use persistence_kit::BackendConfiguration;
use persistence_kit::EstateConfiguration;
use persistence_kit::RowKey;
use persistence_kit::SqliteStorage;
use persistence_kit::SqliteTempStore;

use crate::kit_open_error::kit_open_error;
use crate::store_error::StoreError;

/// SQLite's page cache per connection, as `PRAGMA cache_size` takes it (negative means KiB): 64000 KiB (62.5 MiB), the
/// fork's value (codegraph-ours `configureConnection`, src/db/index.ts).
const PAGE_CACHE_KIB: i64 = -64000;

/// A connection to `path` with SQLite's busy timeout set to `busy_timeout_secs`. The Kit creates a missing file
/// (and its folder), so a reader and the probe check the file exists first. No key is configured and there is no
/// row cache, so a new file is plaintext unless the EE Kit finds `<folder>/db.key`, which it uses to key it. Every
/// connection asks for the fork's 64000 KiB page cache (`PAGE_CACHE_KIB`) and in-memory temporary tables, which the
/// Kit sets as PRAGMAs on open; without them a cold build's writer works through SQLite's 2 MB default cache. The
/// estate id is unused by the SQLite backend and left nil.
///
/// An open failure becomes a `StoreError` through `kit_open_error`.
pub fn kit_storage(path: &Path, busy_timeout_secs: f64) -> Result<SqliteStorage, StoreError> {
    let text = path.to_str().ok_or_else(|| StoreError::InvalidPath { path: path.to_path_buf() })?;
    let backend = BackendConfiguration::Sqlite { path: text.to_string(), busy_timeout_secs };
    let configuration = EstateConfiguration::new(RowKey::nil(), backend)
        .with_sqlite_cache_size(PAGE_CACHE_KIB)
        .with_sqlite_temp_store(SqliteTempStore::Memory);
    SqliteStorage::new(configuration).map_err(|err| kit_open_error(err, path))
}
