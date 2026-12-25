use std::collections::BTreeSet;
use std::path::Path;
use std::sync::atomic::AtomicBool;

use ::index::{now_ms, sync_paths, IndexOptions, NoSearchSink};
use ::repo_state::{ChangeKind, Revision, Vcs};
use ::store::Store;
use ::watch_sync::{classify_store_error, WatchSyncError};
use ::watcher::ChangeSet;

#[allow(clippy::too_many_arguments)]
pub(super) fn bring_graph_to_commit(
    vcs: &dyn Vcs,
    dir: &Path,
    from: &str,
    commit: &str,
    store: &Store,
    tree: &Path,
    options: &IndexOptions,
    cancel: Option<&AtomicBool>,
) -> Result<bool, WatchSyncError> {
    let Ok(changed) = vcs.changed_between(dir, &Revision(from.into()), &Revision(commit.into())) else {
        return Ok(false);
    };
    let paths: BTreeSet<String> = changed
        .into_iter()
        .flat_map(|change| match change.kind {
            ChangeKind::Renamed { from } => vec![change.path, from],
            _ => vec![change.path],
        })
        .collect();
    store.begin_index_job(options.indexed_at.unwrap_or_else(now_ms)).map_err(|e| classify_store_error(&e))?;
    let changes = ChangeSet { changed: paths.into_iter().collect(), ..ChangeSet::default() };
    let options = IndexOptions { job_step: true, git: None, ..options.clone() };
    let result = sync_paths(tree, store, &changes, &options, None, &mut NoSearchSink, &mut |_| {}, cancel)
        .map_err(|e| classify_store_error(&e))?;
    if result.cancelled || !result.success {
        return Err(WatchSyncError::Failed(format!("the graph at {commit} could not be brought from {from}")));
    }
    Ok(true)
}
