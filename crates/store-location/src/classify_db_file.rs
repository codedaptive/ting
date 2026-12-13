//! `classify_db_file`: say what is at a database path through the Kit's admission open, which writes nothing to
//! the file but crash recovery.

use std::path::Path;

use persistence_kit::Storage;
use persistence_kit::StorageError;

use store_kit::StoreError;
use store_kit::READER_BUSY_TIMEOUT_SECS;
use store_schema::STORE_KIT_ID;

use super::admit_error::AdmitError;
use super::admit_existing::admit_existing;
use super::db_file_kind::DbFileKind;

/// What is at `path`:
/// - `NoFile`: nothing, or a directory;
/// - `NotSqlite`: a nonempty regular file the Kit refused either for want of a readable install key (no plaintext
///   SQLite header, so the Kit takes it for an encrypted estate) or with SQLCipher's "file is not a database" (a key
///   that does not decode it);
/// - `NoStoreVersion`: a SQLite file, empty or not, with no version recorded for the store;
/// - `StoreVersion(n)`: a SQLite file recording version `n` for the store.
///
/// A path that is not valid UTF-8 is `InvalidPath`; every other failure, a busy file's among them, is the Kit's
/// error.
///
/// It opens through `admit_existing`, whose doc says what the open writes and which descriptors it holds. The storage
/// is dropped without being activated; on a refusal, `refused` adds one `lstat`, which opens no descriptor.
pub fn classify_db_file(path: &Path) -> Result<DbFileKind, StoreError> {
    match admit_existing(path, READER_BUSY_TIMEOUT_SECS) {
        Ok(None) => Ok(DbFileKind::NoFile),
        Ok(Some(storage)) => match storage.current_schema_version_for(STORE_KIT_ID) {
            Ok(0) => Ok(DbFileKind::NoStoreVersion),
            Ok(version) => Ok(DbFileKind::StoreVersion(version)),
            Err(error) => Err(StoreError::Kit(error)),
        },
        Err(AdmitError::NotUtf8) => Err(StoreError::InvalidPath { path: path.to_path_buf() }),
        Err(AdmitError::Kit(error)) => refused(error, path),
    }
}

/// `NotSqlite` when the admission refused a nonempty regular file at `path` for want of a readable install key or
/// with SQLCipher's "file is not a database"; otherwise the Kit's error. The file is only `lstat`ed.
fn refused(error: StorageError, path: &Path) -> Result<DbFileKind, StoreError> {
    let nonempty_file = std::fs::symlink_metadata(path).is_ok_and(|metadata| metadata.is_file() && metadata.len() > 0);
    let key_unreadable = matches!(
        &error,
        StorageError::BackendUnavailable { reason } if reason.contains("install key")
    );
    let error = StoreError::Kit(error);
    if nonempty_file && (key_unreadable || error.is_not_a_database()) {
        return Ok(DbFileKind::NotSqlite);
    }
    Err(error)
}
