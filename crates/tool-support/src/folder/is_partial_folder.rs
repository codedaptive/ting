use std::path::Path;

use ::ccvcslib::{OwnRepository, Vcs, VcsError};
use ::shared::git::default_vcs;

use super::{jj_folder_prefixes, sparse_checkout_on};

pub fn is_partial_folder(root: &Path) -> bool {
    if !root.join(".jj/working_copy/tree_state").exists() {
        let vcs = default_vcs();
        return matches!(
            vcs.own_repository(root),
            Ok(OwnRepository::Embedded | OwnRepository::OtherWorkingCopy)
        ) && !matches!(sparse_checkout_on(&vcs, root), Ok(false) | Err(VcsError::NotAWorkingCopy));
    }
    jj_folder_prefixes(root).is_some()
}
