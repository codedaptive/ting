use std::path::Path;

use super::recorded_frameworks::recorded_frameworks;
use super::{with_framework_view, FrameworkView};
use crate::FRAMEWORKS_AT_INDEX_KEY;
use ::repo_state::SparseNotRead;
use ::shared::git::Vcs;
use ::store::{Store, StoreError};

pub(crate) fn run_frameworks<V: Vcs + Sync, R>(
    vcs: &V,
    store: &Store,
    root: &Path,
    commit_tree: bool,
    paths: &[String],
    detect: impl FnOnce(&FrameworkView<'_>) -> Option<R>,
    recorded: impl FnOnce(Vec<String>) -> R,
) -> Result<(R, bool), StoreError> {
    match with_framework_view(vcs, root, commit_tree, paths, detect) {
        Ok(Some(result)) => Ok((result, false)),
        Ok(None) | Err(SparseNotRead) => {
            let names = recorded_frameworks(store.metadata(FRAMEWORKS_AT_INDEX_KEY)?.as_deref(), root)?;
            Ok((recorded(names), true))
        }
    }
}
