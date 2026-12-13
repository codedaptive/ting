use graph::disk::path_within_root;
use std::path::{Path, PathBuf};
use tool_support::handlers::xiu::root_relative;

/// A file read from disk: its real path, its index key and its raw bytes, from one read.
pub(super) type OnDisk = (PathBuf, String, Vec<u8>);

/// The real path of `file` inside `root`, its path relative to the canonical root (`root` canonicalized, the form
/// `path_within_root` returns, so a symlinked or Windows verbatim root still matches) in the index's `/`-separated
/// form, and its raw bytes from one read; None when it leaves the root, is not on disk, is no regular file or cannot
/// be read.
pub(super) fn on_disk(root: &Path, file: &str) -> Option<OnDisk> {
    let path = path_within_root(root, file).filter(|path| path.is_file())?;
    let rel = root_relative(&std::fs::canonicalize(root).ok()?, &path)?;
    let bytes = std::fs::read(&path).ok()?;
    Some((path, rel, bytes))
}
