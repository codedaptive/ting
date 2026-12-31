use std::path::Path;

use ::repo_state::{sparse_context, Revision, SparseNotRead, Vcs};
use ::shared::{FileSource, FileSourceError};

pub(super) fn layer_path_after(
    vcs: &dyn Vcs,
    folder: &Path,
    head: &Revision,
    path: &str,
    holds: Option<bool>,
    files: &dyn FileSource,
) -> Result<Option<String>, SparseNotRead> {
    if holds.ok_or(SparseNotRead)? {
        return match files.read_file(&folder.join(path), u64::MAX) {
            Ok(read) => String::from_utf8(read.bytes.ok_or(SparseNotRead)?)
                .map(Some)
                .map_err(|_| SparseNotRead),
            Err(FileSourceError::NotFound) => Ok(None),
            Err(_) => Err(SparseNotRead),
        };
    }
    let (top, prefix) = sparse_context(vcs, folder).ok_or(SparseNotRead)?;
    vcs.file_at_revision(&top, head, &format!("{prefix}{path}")).map_err(|_| SparseNotRead)
}
