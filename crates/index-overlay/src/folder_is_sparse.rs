//! `folder_is_sparse`: whether a layer's folder holds the whole tree, a sparse checkout, or cannot be told.

use std::path::Path;

use ::repo_state::{Vcs, VcsError};

/// Asks `vcs` whether `folder` is a sparse checkout. `Ok(false)` is `Whole`, and so is `NotAWorkingCopy`: a folder
/// with no version control has no sparse checkout. `Ok(true)` is `Sparse`. Any other error is `Unknown`.
pub(super) fn folder_is_sparse(vcs: &dyn Vcs, folder: &Path) -> FolderSparseness {
    match vcs.is_sparse(folder) {
        Ok(false) | Err(VcsError::NotAWorkingCopy) => FolderSparseness::Whole,
        Ok(true) => FolderSparseness::Sparse,
        Err(_) => FolderSparseness::Unknown,
    }
}

/// The three answers `folder_is_sparse` gives (server spec rule 46).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum FolderSparseness {
    /// The folder holds the whole tree, or has no version control and so no sparse checkout.
    Whole,
    /// A sparse checkout leaves tracked paths out of the folder.
    Sparse,
    /// Version control could not answer.
    Unknown,
}
