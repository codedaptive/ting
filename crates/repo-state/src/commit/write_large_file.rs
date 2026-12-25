use std::fs::OpenOptions;
use std::path::Path;

use super::commit_file::CommitFile;
use super::write_tree_file::write_tree_file;
use crate::{Vcs, VcsError};

pub(super) fn write_large_file(
    vcs: &dyn Vcs,
    dir: &Path,
    file: &CommitFile,
    path: &Path,
    max_file_bytes: u64,
) -> Result<(), VcsError> {
    let ids = std::slice::from_ref(&file.id);
    let head = vcs.stored_contents_up_to(dir, ids, max_file_bytes.saturating_add(1))?.concat();
    let is_binary = std::str::from_utf8(&head).is_err_and(|error| error.error_len().is_some());
    let Some(size) = file.size.filter(|_| is_binary) else {
        return write_tree_file(path, &vcs.stored_contents(dir, ids)?.concat());
    };
    write_tree_file(path, &head)?;
    OpenOptions::new()
        .write(true)
        .open(path)
        .and_then(|written| written.set_len(size))
        .map_err(|error| VcsError::Failed(format!("could not size {}: {error}", path.display()).into()))
}
