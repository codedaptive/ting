use super::is_stale;
use crate::folder::{sparse_read_of, SparseRead, SparseTop};
use crate::project::IndexedProject;
use ::ccvcslib::Vcs;
use ::shared::git::default_vcs;
use ::shared::{FileRecord, FileSource};
use std::path::Path;

pub fn stale_unless_left_out(
    project: &IndexedProject,
    top: &SparseTop,
    rel: &str,
    record: Option<&FileRecord>,
    path: &Path,
) -> bool {
    stale_unless_left_out_with(&default_vcs(), project.file_source(), top, rel, record, path)
}

pub(crate) fn stale_unless_left_out_with(
    vcs: &(impl Vcs + ?Sized),
    files: &dyn FileSource,
    top: &SparseTop,
    rel: &str,
    record: Option<&FileRecord>,
    path: &Path,
) -> bool {
    sparse_read_of(vcs, top, rel, false) == SparseRead::Disk && is_stale(files, record, path)
}
