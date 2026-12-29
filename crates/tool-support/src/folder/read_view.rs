use super::{SparseTop, ViewFailed};
use ::ccvcslib::Vcs;
use ::shared::git::canonical_path;
use ::shared::{FileSource, HeldPaths, RevisionFileSource};
use std::path::Path;

pub(crate) fn read_view<R>(
    vcs: &(impl Vcs + Sync),
    root: &Path,
    files: &dyn FileSource,
    top: &SparseTop,
    read: impl FnOnce(&dyn FileSource, &Path) -> R,
) -> Result<R, ViewFailed> {
    let view_top = match top {
        SparseTop::Under { top, .. } => top,
        SparseTop::Held | SparseTop::Unknown => return Err(ViewFailed),
    };
    let revision = vcs.revision(root).map_err(|_| ViewFailed)?;
    let folder = canonical_path(root);
    let source = RevisionFileSource::new(
        vcs,
        view_top,
        Some(&revision),
        Some(HeldPaths {
            source: files,
            is_held: &|_| false,
        }),
    );
    Ok(read(&source, &folder))
}
