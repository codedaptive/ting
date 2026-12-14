//! Raw source reads for answers that report a byte span or a hash of the complete file.

use graph_disk::path_within_root;
use source_data::BoundedSource;
use std::io;
use std::path::{Path, PathBuf};

/// Read a checked path. Xiu hashes the entire file even when indexing skips its contents.
pub fn bytes(read: impl FnOnce(&Path) -> io::Result<BoundedSource>, path: &Path) -> io::Result<Vec<u8>> {
    match read(path)?.bytes {
        Some(bytes) => Ok(bytes),
        // SourceRead exposes only the stamp for oversized files. Preserve the unbounded Xiu hash.
        None => std::fs::read(path),
    }
}

/// The real path, its index key and the raw bytes from a single read.
pub type OnDisk = (PathBuf, String, Vec<u8>);

/// Check containment before the read. Resolve the key in the same canonical form as the path.
pub fn on_disk(
    read: impl FnOnce(&Path) -> io::Result<BoundedSource>,
    root: &Path,
    file: &str,
    key: fn(&Path, &Path) -> Option<String>,
) -> Option<OnDisk> {
    let path = path_within_root(root, file).filter(|path| path.is_file())?;
    let rel = key(&root.canonicalize().ok()?, &path)?;
    let bytes = bytes(read, &path).ok()?;
    Some((path, rel, bytes))
}
