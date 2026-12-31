use std::collections::BTreeSet;
use std::path::Path;

use super::graph_rule_files::graph_rule_files;
use ::repo_state::{scope_paths, Vcs};
use ::watch_sync::WatchSyncError;

pub(super) fn graph_scope_paths(vcs: &dyn Vcs, dir: &Path, tree: &Path) -> Result<BTreeSet<String>, WatchSyncError> {
    Ok(scope_paths(&graph_rule_files(vcs, dir)?, tree))
}
