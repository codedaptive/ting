#[cfg(unix)]
use std::os::unix::fs::MetadataExt;
use std::path::Path;

/// The file's device, inode and bytes when the seed wrote it (the fork's `OwnFile`, seed.ts:565-576). A failed
/// seed removes the file only while all three still match (`still_own`), so a file another process put at the same
/// name since (its own `.gitignore`, the WAL of a database it installed) is never taken for the seed's. Off unix no
/// `OwnFile` is ever read (`OwnFile::read` is None), so a failed seed removes neither file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OwnFile {
    pub dev: u64,
    pub ino: u64,
    pub content: Vec<u8>,
}

impl OwnFile {
    /// The file at `path` now, or None when it cannot be read (gone, or never written). Follows symlinks, as the
    /// fork's `snapshotOwnFile` does (seed.ts:578-585).
    #[cfg(unix)]
    pub(crate) fn read(path: &Path) -> Option<OwnFile> {
        let metadata = std::fs::metadata(path).ok()?;
        let content = std::fs::read(path).ok()?;
        Some(OwnFile { dev: metadata.dev(), ino: metadata.ino(), content })
    }

    /// Off unix: always None, as the header says.
    #[cfg(not(unix))]
    pub(crate) fn read(_path: &Path) -> Option<OwnFile> {
        None
    }
}

/// True when `now` (the file at the name today, None if it is gone) has the device, inode and bytes the seed wrote
/// (`written`): the fork's `removeIfStillOwn` check (seed.ts:587-593).
pub fn still_own(written: &OwnFile, now: Option<&OwnFile>) -> bool {
    now == Some(written)
}
