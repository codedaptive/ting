//! `is_sqlite_io_error`: whether a PersistenceKit error is SQLite's I/O failure (the fork's `isSqliteIoError`).

use persistence_kit::StorageError;

/// True when `err` carries SQLite's message for its I/O failure family, "disk I/O error", in any case. The Kit
/// reports a SQLite failure as text (`StorageError::BackendError { underlying }`, SQLite's message passed on by
/// its binding with the Kit's prefix), so SQLite's extended code is not available and the message is all there is
/// to match. The fork matches the same message when no code survived.
pub(crate) fn is_sqlite_io_error(err: &StorageError) -> bool {
    err.to_string().to_lowercase().contains("disk i/o error")
}
