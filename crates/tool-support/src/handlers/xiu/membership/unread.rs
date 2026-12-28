use crate::folder::{sparse_hold_of, sparse_top_of, SparseHold, SparseTop};
use crate::handlers::xiu::Unread;
use crate::project::IndexedProject;
use ::ccvcslib::Vcs;
use ::server_core::projects::ProjectHandle;
use ::shared::git::default_vcs;

pub fn unread(project: &IndexedProject, rel: &str) -> Option<Unread> {
    let vcs = default_vcs();
    unread_with(&vcs, project.has_base(), &sparse_top_of(&vcs, project.root()), rel)
}

pub(crate) fn unread_with(
    vcs: &(impl Vcs + ?Sized),
    has_base: bool,
    top: &SparseTop,
    rel: &str,
) -> Option<Unread> {
    match sparse_hold_of(vcs, top, rel) {
        SparseHold::Unknown => Some(Unread::Unknown),
        SparseHold::LeftOut(_) if !has_base => Some(Unread::LeftOut),
        SparseHold::Held | SparseHold::LeftOut(_) => None,
    }
}
