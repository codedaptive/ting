use std::collections::BTreeSet;
use std::path::Path;

use super::base_changed_paths::base_changed_paths;
use super::sparse_membership::SparseMembership;
use super::{FolderSparseness, OverlayError};
use ::repo_state::{Revision, Vcs};

pub(super) fn left_out_changes(
    vcs: &dyn Vcs,
    root: &Path,
    parent: Option<&str>,
    head: &Revision,
    membership: &SparseMembership<'_>,
) -> Result<BTreeSet<String>, OverlayError> {
    if membership.sparseness == FolderSparseness::Whole {
        return Ok(BTreeSet::new());
    }
    let mut paths = base_changed_paths(vcs, root, parent, head).map_err(OverlayError::Vcs)?;
    paths.retain(|path| membership.holds(path) == Some(false));
    Ok(paths)
}
