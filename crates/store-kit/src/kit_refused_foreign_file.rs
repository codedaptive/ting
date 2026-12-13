//! `kit_refused_foreign_file`: whether a Kit open failure means the file at `path` is not a SQLite database.
//!
//! Uses `unsafe` for one call, `libc::access`: the standard library has no way to ask whether a file is readable
//! without opening it, and opening it is what this function must not do (see the function's comment).

use std::path::Path;

use persistence_kit::StorageError;

/// True when the Kit refused `path` over an estate key and `path` is a nonempty regular file this process can read
/// (on unix; elsewhere every such file counts as readable).
///
/// The EE PersistenceKit classifies a nonempty file without SQLite's header as an encrypted estate and fails while
/// loading its key ("install key ..." or "estate key ..."), not with SQLite's NOTADB. A readable, nonempty regular
/// file refused that way is foreign (a lost-key encrypted index looks the same; `has_key_refused_db_file` asks the
/// same question of an open); an unreadable file is left out, so it stays `Unreadable` as other open failures
/// are. The Kit that fails with NOTADB never produces the key text, so this is false there.
///
/// It opens no descriptor on `path`: only `stat`, and on unix `access`. A live SQLite connection in this process may
/// hold POSIX locks on the file, and closing any descriptor on it would drop them all, since fcntl locks belong to
/// the process.
pub fn kit_refused_foreign_file(error: &StorageError, path: &Path) -> bool {
    let StorageError::BackendError { underlying } = error else {
        return false;
    };
    if !underlying.contains("install key") && !underlying.contains("estate key") {
        return false;
    }
    match std::fs::metadata(path) {
        Ok(metadata) if metadata.is_file() && metadata.len() > 0 => readable(path),
        _ => false,
    }
}

#[cfg(unix)]
fn readable(path: &Path) -> bool {
    use std::os::unix::ffi::OsStrExt;

    let Ok(text) = std::ffi::CString::new(path.as_os_str().as_bytes()) else {
        return false;
    };
    // SAFETY: `text` is a NUL-terminated string that lives across the call; `access` only reads it.
    unsafe { libc::access(text.as_ptr(), libc::R_OK) == 0 }
}

// The fork has no readability check off unix, and Tessera matches it.
#[cfg(not(unix))]
fn readable(_path: &Path) -> bool {
    true
}
