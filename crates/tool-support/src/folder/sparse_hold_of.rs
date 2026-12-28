use std::path::Path;

use ::ccvcslib::Vcs;

use super::{SparseHold, SparseTop};

pub(crate) fn sparse_hold_of(vcs: &(impl Vcs + ?Sized), top: &SparseTop, path: &str) -> SparseHold {
    let (top, prefix) = match top {
        SparseTop::Held => return SparseHold::Held,
        SparseTop::Unknown => return SparseHold::Unknown,
        SparseTop::Under { top, prefix } => (top, prefix),
    };
    if Path::new(path).is_absolute() {
        return SparseHold::Held;
    }
    match vcs.sparse_leaves_out(top, &format!("{prefix}{path}")) {
        Ok(false) => SparseHold::Held,
        Ok(true) => SparseHold::LeftOut(top.clone()),
        Err(_) => SparseHold::Unknown,
    }
}
