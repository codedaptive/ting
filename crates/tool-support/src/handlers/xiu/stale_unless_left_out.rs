use super::{held_by_sparse, is_stale};
use crate::project::IndexedProject;
use ::ccvcslib::Vcs;
use ::server_core::projects::ProjectHandle;
use ::shared::git::default_vcs;
use ::shared::{FileRecord, FileSource};
use std::path::{Path, PathBuf};

pub fn stale_unless_left_out(
    project: &IndexedProject,
    rel: &str,
    record: Option<&FileRecord>,
    path: &Path,
) -> bool {
    let vcs = default_vcs();
    is_stale(project.file_source(), record, path)
        && held_by_sparse(&vcs, ::repo_state::root_prefix(&vcs, project.root()).as_ref(), rel)
}

pub(crate) fn stale_unless_left_out_with(
    vcs: &(impl Vcs + ?Sized),
    files: &dyn FileSource,
    sparse: Option<&(PathBuf, String)>,
    rel: &str,
    record: Option<&FileRecord>,
    path: &Path,
) -> bool {
    is_stale(files, record, path) && held_by_sparse(vcs, sparse, rel)
}
