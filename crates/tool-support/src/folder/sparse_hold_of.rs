use std::path::Path;

use ::ccvcslib::Vcs;

use super::{SparseHold, SparseTop};

pub fn sparse_hold_of(vcs: &(impl Vcs + ?Sized), top: &SparseTop, path: &str) -> SparseHold {
    let (top, prefix, left_out) = match top {
        SparseTop::Held => return SparseHold::Held,
        SparseTop::Unknown => return SparseHold::Unknown,
        SparseTop::Under { top, prefix, left_out } => (top, prefix, left_out),
    };
    if Path::new(path).is_absolute() {
        return SparseHold::Held;
    }
    let Some(left_out) = left_out else {
        return SparseHold::Unknown;
    };
    if left_out.contains(path) && std::fs::symlink_metadata(top.join(prefix).join(path)).is_err() {
        return SparseHold::LeftOut(top.clone());
    }
    match vcs.sparse_leaves_out(top, &format!("{prefix}{path}")) {
        Ok(false) => SparseHold::Held,
        Ok(true) => SparseHold::LeftOut(top.clone()),
        Err(_) => SparseHold::Unknown,
    }
}
