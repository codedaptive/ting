//! `OwnFile::read`: a file's identity and bytes as they are now.
//!
//! Off unix there is no device and inode to read, so it gives no identity (None) and `still_own` is never true. Only
//! a failed seed's cleanup depends on it (`owned` in clean_up_seed_files.rs:23-24), which then removes nothing. A
//! `link_into_place` clears a stale `-wal`, `-shm` and `-journal` under the writer lock before it installs
//! (install_seed.rs:46-50). So off unix a failed seed leaves at most its `.gitignore` (the one every data
//! directory carries) and an empty WAL, which the next seed's install clears, and no file another process put
//! there is ever taken.

#[cfg(unix)]
use std::os::unix::fs::MetadataExt;
use std::path::Path;

use super::OwnFile;

impl OwnFile {
    /// The file at `path` now, or None when it cannot be read (gone, or never written). Follows symlinks, as the
    /// fork's `snapshotOwnFile` does (seed.ts:578-585).
    #[cfg(unix)]
    pub(super) fn read(path: &Path) -> Option<OwnFile> {
        let metadata = std::fs::metadata(path).ok()?;
        let content = std::fs::read(path).ok()?;
        Some(OwnFile { dev: metadata.dev(), ino: metadata.ino(), content })
    }

    /// Off unix: always None, as the header says.
    #[cfg(not(unix))]
    pub(super) fn read(_path: &Path) -> Option<OwnFile> {
        None
    }
}
