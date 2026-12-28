use super::is_stale;
use crate::folder::SparseHold;
use crate::project::IndexedProject;
use ::ccvcslib::Vcs;
use ::server_core::projects::ProjectHandle;
use ::shared::git::default_vcs;
use ::shared::{FileRecord, FileSource};
use std::path::Path;

pub fn stale_unless_left_out(
    project: &IndexedProject,
    rel: &str,
    record: Option<&FileRecord>,
    path: &Path,
) -> bool {
    stale_unless_left_out_with(&default_vcs(), project.file_source(), project.root(), rel, record, path)
}

pub(crate) fn stale_unless_left_out_with(
    vcs: &(impl Vcs + ?Sized),
    files: &dyn FileSource,
    root: &Path,
    rel: &str,
    record: Option<&FileRecord>,
    path: &Path,
) -> bool {
    matches!(crate::folder::sparse_hold_of(vcs, root, rel), SparseHold::Held) && is_stale(files, record, path)
}
