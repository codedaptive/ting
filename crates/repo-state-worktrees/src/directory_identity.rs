//! `DirectoryIdentity`: what makes a directory the same directory, however its path is spelled.

/// A directory's identity, read from the filesystem with links followed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum DirectoryIdentity {
    /// The device and inode numbers; built on unix.
    #[cfg_attr(not(unix), allow(dead_code))]
    Inode { dev: u64, ino: u64 },
    /// The canonical path as a string; built off unix, where no stable inode is read.
    #[cfg_attr(unix, allow(dead_code))]
    Path(String),
}

/// Inodes match when device and inode are both equal. Paths match when equal after lowercasing both, since NTFS
/// ignores case. An inode never matches a path.
pub(super) fn same_identity(a: &DirectoryIdentity, b: &DirectoryIdentity) -> bool {
    match (a, b) {
        (DirectoryIdentity::Inode { dev: da, ino: ia }, DirectoryIdentity::Inode { dev: db, ino: ib }) => {
            da == db && ia == ib
        }
        (DirectoryIdentity::Path(pa), DirectoryIdentity::Path(pb)) => pa.to_lowercase() == pb.to_lowercase(),
        _ => false,
    }
}
