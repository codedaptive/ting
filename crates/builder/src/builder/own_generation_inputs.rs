use std::path::Path;

use ::repo_state::{git_common_dir, outside_inputs_digest, scope_digest, Vcs};
use ::store::identity::OwnGenerationInputs;
use ::watch_sync::WatchSyncError;

pub(super) fn own_generation_inputs(vcs: &dyn Vcs, root: &Path) -> Result<OwnGenerationInputs, WatchSyncError> {
    let repository = git_common_dir(vcs, root).ok_or_else(|| {
        WatchSyncError::Failed(format!("could not read the repository of {}", root.display()))
    })?;
    let sparse = vcs.is_sparse(root).unwrap_or(false);
    Ok(OwnGenerationInputs {
        scope_digest: scope_digest(vcs, root),
        outside_inputs_digest: outside_inputs_digest(vcs, &repository),
        sparse_membership: sparse.then(|| vcs.sparse_patterns(root).ok()).flatten().map(|sparse| sparse.patterns),
    })
}
