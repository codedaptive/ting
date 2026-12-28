use std::path::Path;

use ::ccvcslib::{Vcs, VcsError};
use ::shared::git::canonical_path;

use super::SparseHold;

pub(crate) fn sparse_hold_of(vcs: &(impl Vcs + ?Sized), root: &Path, path: &str) -> SparseHold {
    let top = match vcs.working_copy_root(root) {
        Ok(top) => canonical_path(&top),
        Err(VcsError::NotAWorkingCopy) => return SparseHold::Held,
        Err(_) => return SparseHold::Unknown,
    };
    let canonical_root = canonical_path(root);
    let Ok(below) = canonical_root.strip_prefix(&top) else {
        return SparseHold::Held;
    };
    let prefix: String = below
        .components()
        .map(|part| format!("{}/", part.as_os_str().to_string_lossy()))
        .collect();
    if Path::new(path).is_absolute() {
        return SparseHold::Held;
    }
    match vcs.sparse_leaves_out(&top, &format!("{prefix}{path}")) {
        Ok(false) => SparseHold::Held,
        Ok(true) => SparseHold::LeftOut(top),
        Err(_) => SparseHold::Unknown,
    }
}
