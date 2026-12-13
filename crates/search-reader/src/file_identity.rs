//! `file_identity`: which file a path names now.

use std::path::Path;

/// The identity of the file at `path` (its device and inode on Unix), or `None` when there is none. A reader keeps
/// the identity of the sidecar it opened: a discard deletes the file and the next writer creates another at the same
/// path, which the reader's open connection would never see. Elsewhere every existing file is the same identity, so
/// only a deleted sidecar is noticed.
pub(super) fn file_identity(path: &Path) -> Option<(u64, u64)> {
    let meta = std::fs::metadata(path).ok().filter(|m| m.is_file())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        Some((meta.dev(), meta.ino()))
    }
    #[cfg(not(unix))]
    {
        let _ = meta;
        Some((0, 0))
    }
}
