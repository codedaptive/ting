use std::path::{Path, PathBuf};

use ::repo_state::{repository_rule_files, Vcs};
use ::watch_sync::WatchSyncError;

pub(super) fn graph_rule_files(vcs: &dyn Vcs, dir: &Path) -> Result<Vec<PathBuf>, WatchSyncError> {
    repository_rule_files(vcs, dir)
        .map_err(|e| WatchSyncError::Failed(format!("could not read the rule files of {}: {e}", dir.display())))
}
