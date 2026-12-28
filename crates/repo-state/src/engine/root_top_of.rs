use std::path::Path;

use super::RootTop;
use crate::{Vcs, VcsError};
use ::shared::git::canonical_path;

pub fn root_top_of<V: Vcs + ?Sized>(vcs: &V, root: &Path) -> RootTop {
    let top = match vcs.working_copy_root(root) {
        Ok(top) => canonical_path(&top),
        Err(VcsError::NotAWorkingCopy) => return RootTop::Held,
        Err(_) => return RootTop::Unknown,
    };
    let canonical_root = canonical_path(root);
    let Ok(below) = canonical_root.strip_prefix(&top) else {
        return RootTop::Held;
    };
    let prefix = below
        .components()
        .map(|part| format!("{}/", part.as_os_str().to_string_lossy()))
        .collect();
    RootTop::Under { top, prefix }
}
