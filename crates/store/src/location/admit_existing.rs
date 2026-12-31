//! `admit_existing`: open the store already at a path through the Kit's admission open, creating nothing.

use std::path::Path;

use persistence_kit::BackendConfiguration;
use persistence_kit::EstateConfiguration;
use persistence_kit::RowKey;
use persistence_kit::SqliteStorage;

use super::admit_error::AdmitError;

/// The storage at `path`, or `Ok(None)` when nothing is there. A path that is not valid UTF-8 is `NotUtf8`; every
/// other failure, a busy file's among them, is the Kit's error.
///
/// It opens through the Kit's admission open, which never creates the file, never mints or restores a key, does not
/// switch to WAL and does not checkpoint on close; an empty `-wal` and a `-shm` may appear beside a WAL file. The one
/// write to the main file is SQLite's crash recovery: a hot `-journal` left by a crashed writer is rolled back into
/// the main file by the first read, as any open does. The storage is not activated: reads work, and writes refuse
/// until `activate`. It opens no descriptor of its own on the file: only the admission's SQLite connection, whose
/// header read goes through that connection's own descriptor and whose close SQLite defers while another connection
/// in this process holds locks. Closing any other descriptor on the file would drop every POSIX lock this process
/// holds on it, a live writer's included.
pub fn admit_existing(
    path: &Path,
    busy_timeout_secs: f64,
) -> Result<Option<SqliteStorage>, AdmitError> {
    crate::sqlite_memstatus_off();
    let text = path.to_str().ok_or(AdmitError::NotUtf8)?;
    let backend = BackendConfiguration::Sqlite {
        path: text.to_string(),
        busy_timeout_secs,
    };
    SqliteStorage::admit(EstateConfiguration::new(RowKey::nil(), backend))
        .map_err(AdmitError::Kit)
}
