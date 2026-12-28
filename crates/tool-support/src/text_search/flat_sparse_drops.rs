use ::ccvcslib::VcsError;
use std::path::Path;

pub(crate) fn flat_sparse_drops(vcs: &(impl ::ccvcslib::Vcs + ?Sized), top: &Path) -> bool {
    !matches!(vcs.is_sparse(top), Ok(false) | Err(VcsError::NotAWorkingCopy))
}
