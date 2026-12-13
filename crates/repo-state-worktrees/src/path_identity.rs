//! `path_identity`: the string that names a folder however its path is spelled.

use std::path::Path;

/// `p`'s canonical path (links followed, `..` resolved) as a string, lowercased on Windows because NTFS ignores
/// case there. Two spellings of one folder give one string, so it identifies a folder where no inode is at hand.
pub(super) fn path_identity(p: &Path) -> String {
    let real = ::shared_paths::canonical_path(p).to_string_lossy().into_owned();
    if cfg!(windows) {
        real.to_lowercase()
    } else {
        real
    }
}
