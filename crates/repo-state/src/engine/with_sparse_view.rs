use std::path::Path;

use super::sparse_context::sparse_context;
use super::{held_in_working_copy, SparseNotRead};
use crate::Vcs;
use ::shared::{HeldPaths, RevisionFileSource};
use ::source_files::DiskFileSource;

pub fn with_sparse_view<V: Vcs + Sync, R>(
    vcs: &V,
    root: &Path,
    read: impl FnOnce(&RevisionFileSource<'_, V>, &Path) -> R,
) -> Result<R, SparseNotRead> {
    let (top, prefix) = sparse_context(vcs, root).ok_or(SparseNotRead)?;
    let revision = vcs.revision(root).ok();
    let folder = top.join(prefix);
    let is_held = held_in_working_copy(vcs, &top);
    let files = RevisionFileSource::new(
        vcs,
        &top,
        revision.as_ref(),
        Some(HeldPaths { source: &DiskFileSource, is_held: &is_held }),
    );
    Ok(read(&files, &folder))
}
