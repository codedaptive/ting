use std::path::Path;

use ::ccvcslib::Vcs;
use ::graph::disk::path_within_root;
use ::server_core::projects::ProjectHandle;
use ::shared::git::default_vcs;

use crate::project::IndexedProject;

pub fn view_file_bytes(project: &IndexedProject, path: &str) -> Option<Vec<u8>> {
    view_file_bytes_with(&default_vcs(), ProjectHandle::root(project), project.has_base(), path)
}

pub(crate) fn view_file_bytes_with(vcs: &impl Vcs, root: &Path, layered: bool, path: &str) -> Option<Vec<u8>> {
    let left_out = || {
        ::repo_state::root_prefix(vcs, root).is_some_and(|(top, prefix)| {
            matches!(vcs.sparse_leaves_out(&top, &format!("{prefix}{path}")), Ok(true))
        })
    };
    if layered && left_out() {
        let revision = vcs.revision(root).ok()?;
        return vcs.file_bytes_at_revision(root, &revision, path).ok().flatten();
    }
    std::fs::read(path_within_root(root, path)?).ok()
}
