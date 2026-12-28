use super::held_by_sparse;
use crate::project::IndexedProject;
use ::ccvcslib::Vcs;
use ::server_core::projects::ProjectHandle;
use ::shared::git::default_vcs;
use std::path::PathBuf;

pub fn left_out_flat(project: &IndexedProject, rel: &str) -> bool {
    let vcs = default_vcs();
    let has_base = project.has_base();
    let sparse = if has_base {
        None
    } else {
        ::repo_state::root_prefix(&vcs, project.root())
    };
    left_out_flat_with(&vcs, has_base, sparse.as_ref(), rel)
}

pub(crate) fn left_out_flat_with(
    vcs: &(impl Vcs + ?Sized),
    has_base: bool,
    sparse: Option<&(PathBuf, String)>,
    rel: &str,
) -> bool {
    !has_base && !held_by_sparse(vcs, sparse, rel)
}
