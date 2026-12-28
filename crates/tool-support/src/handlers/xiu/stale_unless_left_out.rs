use super::is_stale;
use crate::folder::{sparse_hold_of, sparse_top_of, SparseHold, SparseTop};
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
    let vcs = default_vcs();
    stale_unless_left_out_with(
        &vcs,
        project.file_source(),
        &sparse_top_of(&vcs, project.root()),
        rel,
        record,
        path,
    )
}

pub(crate) fn stale_unless_left_out_with(
    vcs: &(impl Vcs + ?Sized),
    files: &dyn FileSource,
    top: &SparseTop,
    rel: &str,
    record: Option<&FileRecord>,
    path: &Path,
) -> bool {
    matches!(sparse_hold_of(vcs, top, rel), SparseHold::Held) && is_stale(files, record, path)
}
