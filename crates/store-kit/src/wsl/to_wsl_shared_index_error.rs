//! `to_wsl_shared_index_error`: the WSL guidance in place of an I/O error, when it applies (the fork's
//! `toWslSharedIndexError`).

use std::path::Path;

use persistence_kit::StorageError;

use super::is_sqlite_io_error::is_sqlite_io_error;
use super::is_windows_drive_mount::is_windows_drive_mount;
use super::is_wsl_windows_drive::is_wsl_windows_drive;
use super::wsl_shared_index_error::WslSharedIndexError;
use graph_data::DEFAULT_INDEX_DIR;

/// The error to report in place of `err`, raised on the database at `db_path`: a `WslSharedIndexError` when a SQLite
/// I/O error hit the index in the default data directory (`.ccting`) of a project on a Windows drive under WSL,
/// else `None` (report `err` unchanged).
///
/// Only `.ccting` counts: it is the directory Windows opens too. A WSL index that already has its own directory
/// (`.ccting-wsl`, or any `CCTING_DIR`) hit some other I/O failure, and the advice would mislead.
///
/// `is_wsl` decides WSL for tests: `None` detects it (`is_wsl_windows_drive`), `Some(w)` takes `w` and checks only
/// that the path is under `/mnt/<drive>`.
pub(crate) fn to_wsl_shared_index_error(
    err: &StorageError,
    db_path: &Path,
    is_wsl: Option<bool>,
) -> Option<WslSharedIndexError> {
    if !is_sqlite_io_error(err) {
        return None;
    }
    let data_dir = db_path.parent()?;
    if data_dir.file_name()? != DEFAULT_INDEX_DIR {
        return None;
    }
    let on_wsl_windows_drive = match is_wsl {
        None => is_wsl_windows_drive(db_path),
        Some(wsl) => wsl && is_windows_drive_mount(&db_path.to_string_lossy()),
    };
    on_wsl_windows_drive.then(|| WslSharedIndexError { reason: err.to_string(), data_dir: data_dir.to_path_buf() })
}
