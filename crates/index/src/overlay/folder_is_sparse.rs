use std::path::Path;

use super::folder_sparseness::FolderSparseness;
use ::repo_state::{Vcs, VcsError};

pub fn folder_is_sparse(vcs: &dyn Vcs, folder: &Path) -> FolderSparseness {
    match vcs.is_sparse(folder) {
        Ok(false) | Err(VcsError::NotAWorkingCopy) => FolderSparseness::Whole,
        Ok(true) => FolderSparseness::Sparse,
        Err(_) => FolderSparseness::Unknown,
    }
}
