//! `has_key_refused_db_file_in`: identify a nonempty database file the Kit refuses to open over an estate key, for
//! a given data-folder name.

use std::path::Path;

use store_kit::kit_refused_foreign_file;
use store_kit::kit_storage;
use store_kit::StoreError;
use store_kit::READER_BUSY_TIMEOUT_SECS;

use super::database_path_in::database_path_in;

/// True only when the database file in the data folder `folder` names (as `CCTING_DIR` would carry it; see
/// `database_path_in`) is a nonempty, readable regular file that the Kit refused to open over an estate key
/// ("estate key ..." or "install key ..."). SQLite's own NOTADB carries no key text, so it answers false, as does
/// any other open failure and a successful open.
///
/// On the EE Kit a nonempty file without SQLite's header and an encrypted index whose `db.key` is lost answer the
/// same: the Kit cannot tell them apart. This is a question beside `has_foreign_db_file_in`, not a classification.
///
/// A missing or empty file answers false without opening it: the Kit would create a missing file, and on an empty
/// one it switches to WAL and writes a page. It opens no descriptor of its own on the file, only the Kit's SQLite
/// connection, whose close SQLite defers while a live connection holds locks, plus `stat` and `access`; so a live
/// writer's POSIX locks survive. It inherits the Kit's key custody: when a backup record for the folder exists, the
/// Kit's open can restore `db.key` beside the file.
pub fn has_key_refused_db_file_in(project_root: &Path, folder: Option<&str>) -> bool {
    let path = database_path_in(project_root, folder);
    if !std::fs::metadata(&path).is_ok_and(|metadata| metadata.is_file() && metadata.len() > 0) {
        return false;
    }
    match kit_storage(&path, READER_BUSY_TIMEOUT_SECS) {
        Err(StoreError::Kit(error)) => kit_refused_foreign_file(&error, &path),
        _ => false,
    }
}
