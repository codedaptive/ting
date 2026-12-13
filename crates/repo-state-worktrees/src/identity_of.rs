//! `identity_of`: a directory's identity as the filesystem reports it.

use std::fs;
use std::path::Path;

use super::directory_identity::DirectoryIdentity;
#[cfg(not(unix))]
use super::path_identity::path_identity;

/// The identity of what `path` names, links followed. Its stat error is returned as is, so callers can tell
/// absence from other failures. On unix it is the device and inode, and `Ok(None)` when the inode is 0 (some
/// filesystems report no inodes, so 0 identifies nothing); elsewhere it is `path_identity`, the canonical path
/// case folded on Windows.
pub(super) fn identity_of(path: &Path) -> std::io::Result<Option<DirectoryIdentity>> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let meta = fs::metadata(path)?;
        Ok((meta.ino() != 0).then(|| DirectoryIdentity::Inode { dev: meta.dev(), ino: meta.ino() }))
    }
    #[cfg(not(unix))]
    {
        fs::metadata(path)?;
        Ok(Some(DirectoryIdentity::Path(path_identity(path))))
    }
}
