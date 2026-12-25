use std::fs::OpenOptions;
use std::path::Path;

use super::write_tree_file::write_tree_file;
use crate::VcsError;

pub(super) fn write_large_file(path: &Path, size: u64) -> Result<(), VcsError> {
    write_tree_file(path, &[])?;
    OpenOptions::new()
        .write(true)
        .open(path)
        .and_then(|written| written.set_len(size))
        .map_err(|error| VcsError::Failed(format!("could not size {}: {error}", path.display()).into()))
}
