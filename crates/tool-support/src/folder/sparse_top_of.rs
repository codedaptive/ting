use std::path::Path;

use ::ccvcslib::{Vcs, VcsError};
use ::repo_state::read_left_out_paths;
use ::shared::git::canonical_path;

use super::{sparse_checkout_on, SparseTop};

pub fn sparse_top_of(vcs: &dyn Vcs, root: &Path) -> SparseTop {
    let top = match vcs.working_copy_root(root) {
        Ok(top) => canonical_path(&top),
        Err(VcsError::NotAWorkingCopy) => return SparseTop::Held,
        Err(_) => return SparseTop::Unknown,
    };
    let canonical_root = canonical_path(root);
    let Ok(below) = canonical_root.strip_prefix(&top) else {
        return SparseTop::Held;
    };
    match sparse_checkout_on(vcs, &top) {
        Ok(true) => {}
        Ok(false) | Err(VcsError::NotAWorkingCopy) => return SparseTop::Held,
        Err(_) => return SparseTop::Unknown,
    }
    let prefix = below
        .components()
        .map(|part| format!("{}/", part.as_os_str().to_string_lossy()))
        .collect();
    SparseTop::Under { top, prefix, left_out: read_left_out_paths(vcs, root) }
}
