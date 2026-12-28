use super::file_stale_with;
use crate::folder::sparse_top_of;
use crate::project::IndexedProject;
use ::server_core::projects::ProjectHandle;
use ::shared::git::default_vcs;
use std::path::Path;

pub fn file_stale(project: &IndexedProject, rel: &str, path: &Path) -> bool {
    file_stale_with(
        project,
        &sparse_top_of(&default_vcs(), project.root()),
        rel,
        path,
    )
}
