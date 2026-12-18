//! `kit_refused_foreign_file`: whether a Kit open failure means the file at `path` is not a SQLite database.
//!
//! Uses `unsafe` for one call, `libc::access`: the standard library has no way to ask whether a file is readable
//! without opening it, and opening it is what this function must not do (see the function's comment).

use std::path::Path;

use persistence_kit::StorageError;

pub(crate) fn kit_refused_foreign_file(error: &StorageError, path: &Path) -> bool {
    let (StorageError::BackendError { underlying }
    | StorageError::BackendUnavailable { reason: underlying }) = error
    else {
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
