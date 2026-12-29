use std::path::Path;

use ::repo_state::{sparse_context, Revision, SparseNotRead, Vcs};

pub(super) fn layer_path_after(
    vcs: &dyn Vcs,
    folder: &Path,
    head: &Revision,
    path: &str,
    holds: Option<bool>,
) -> Result<Option<String>, SparseNotRead> {
    if holds.ok_or(SparseNotRead)? {
        return Ok(std::fs::read_to_string(folder.join(path)).ok());
    }
    let (top, prefix) = sparse_context(vcs, folder).ok_or(SparseNotRead)?;
    vcs.file_at_revision(&top, head, &format!("{prefix}{path}")).map_err(|_| SparseNotRead)
}
