use crate::folder::{revision_bytes, sparse_read_of, SparseRead, SparseTop};
use crate::handlers::xiu::PathRead;
use ::ccvcslib::Vcs;
use ::shared::FileSource;
use std::path::Path;

pub(crate) fn path_read_with(
    vcs: &(impl Vcs + Sync),
    root: &Path,
    files: &dyn FileSource,
    has_base: bool,
    top: &SparseTop,
    rel: &str,
) -> PathRead {
    match sparse_read_of(vcs, top, rel, has_base) {
        SparseRead::Disk => PathRead::Folder,
        SparseRead::Unread(reason) => PathRead::Unread(reason),
        SparseRead::View(reason) => revision_bytes(vcs, root, files, top, rel)
            .map_or(PathRead::Unread(reason), PathRead::View),
    }
}
