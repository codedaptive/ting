use super::path_read_with;
use crate::folder::SparseTop;
use crate::handlers::xiu::PathRead;
use crate::project::IndexedProject;
use ::server_core::projects::ProjectHandle;
use ::shared::git::default_vcs;

pub fn path_read(project: &IndexedProject, top: &SparseTop, rel: &str) -> PathRead {
    path_read_with(
        &default_vcs(),
        project.root(),
        project.file_source(),
        project.has_base(),
        top,
        rel,
    )
}
