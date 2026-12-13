//! `kit_open_error`: a PersistenceKit failure to open the index file, as a `StoreError`.

use std::path::Path;

use persistence_kit::StorageError;

use crate::kit_error::kit_error;
use crate::kit_refused_foreign_file::kit_refused_foreign_file;
use crate::store_error::StoreError;

/// The `StoreError` for `err`, raised by the Kit while opening `path`.
///
/// The EE Kit refuses a nonempty file without SQLite's header over its estate key, not with SQLite's NOTADB. When
/// `kit_refused_foreign_file` says that is what happened, the result is a Kit backend error carrying SQLite's NOTADB
/// text followed by the Kit's own, so `StoreError::is_not_a_database` answers the same on both Kits. Any other error
/// goes through `kit_error`.
pub(crate) fn kit_open_error(err: StorageError, path: &Path) -> StoreError {
    if kit_refused_foreign_file(&err, path) {
        return StoreError::Kit(StorageError::BackendError { underlying: format!("file is not a database ({err})") });
    }
    kit_error(err, path)
}
