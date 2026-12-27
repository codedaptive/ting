use ::ccvcslib::Vcs;
use std::path::{Path, PathBuf};

pub fn held_by_sparse(
    vcs: &(impl Vcs + ?Sized),
    sparse: Option<&(PathBuf, String)>,
    rel: &str,
) -> bool {
    !(Path::new(rel).is_relative()
        && sparse.is_some_and(|(top, prefix)| {
            matches!(vcs.sparse_leaves_out(top, &format!("{prefix}{rel}")), Ok(true))
        }))
}
