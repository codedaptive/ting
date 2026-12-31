use super::{sparse_hold_of, SparseHold, SparseRead, SparseTop, Unread};
use ::ccvcslib::Vcs;

pub fn sparse_read_of(
    vcs: &(impl Vcs + ?Sized),
    top: &SparseTop,
    path: &str,
    layered: bool,
) -> SparseRead {
    let reason = match sparse_hold_of(vcs, top, path) {
        SparseHold::Held => return SparseRead::Disk,
        SparseHold::LeftOut(_) => Unread::LeftOut,
        SparseHold::Unknown => Unread::Unknown,
    };
    if layered {
        SparseRead::View(reason)
    } else {
        SparseRead::Unread(reason)
    }
}
