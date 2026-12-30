use std::path::Path;

use ::index::overlay::{folder_is_sparse, FolderSparseness};
use ::repo_state::{git_common_dir, outside_inputs_digest, read_left_out_paths, try_scope_digest, Vcs};
use ::store::identity::OwnGenerationInputs;
use ::watch_sync::WatchSyncError;

pub(super) fn own_generation_inputs(vcs: &dyn Vcs, root: &Path) -> Result<OwnGenerationInputs, WatchSyncError> {
    let repository = git_common_dir(vcs, root).ok_or_else(|| {
        WatchSyncError::Failed(format!("could not read the repository of {}", root.display()))
    })?;
    let unread = || {
        WatchSyncError::Failed(format!("could not read the sparse membership of {}", root.display()))
    };
    let sparse_membership = match folder_is_sparse(vcs, root) {
        FolderSparseness::Sparse if !read_left_out_paths(vcs, root).ok_or_else(unread)?.is_empty() => {
            Some(vcs.sparse_patterns(root).map_err(|_| unread())?.patterns)
        }
        FolderSparseness::Sparse | FolderSparseness::Whole => None,
        FolderSparseness::Unknown => return Err(unread()),
    };
    Ok(OwnGenerationInputs {
        scope_digest: try_scope_digest(vcs, root).map_err(|error| {
            WatchSyncError::Failed(format!("could not read the scope of {}: {error}", root.display()))
        })?,
        outside_inputs_digest: outside_inputs_digest(vcs, &repository),
        sparse_membership,
    })
}
