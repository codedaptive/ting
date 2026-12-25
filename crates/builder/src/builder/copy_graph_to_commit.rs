use std::collections::BTreeMap;
use std::path::Path;
use std::sync::atomic::AtomicBool;

use super::bring_layer_over_parent::bring_layer_over_parent;
use super::bring_root_to_commit::bring_root_to_commit;
use super::graph_scope_paths::graph_scope_paths;
use super::open_preparing_graph::open_preparing_graph;
use super::parent_graph::parent_graph;
use super::snapshot_graph_source::snapshot_graph_source;
use crate::GraphTarget;
use ::index::IndexOptions;
use ::repo_state::Vcs;
use ::store::location::remove_database_files;
use ::store::registry::{GraphRecord, RegistryState};
use ::store::{Store, StoreError};
use ::watch_sync::{classify_store_error, WatchSyncError};

#[allow(clippy::too_many_arguments)]
pub(super) fn copy_graph_to_commit(
    state_dir: &Path,
    vcs: &dyn Vcs,
    target: &GraphTarget,
    registry: &RegistryState,
    source: &GraphRecord,
    preparing: &Path,
    tree: &Path,
    files: &BTreeMap<String, String>,
    options: &IndexOptions,
    cancel: Option<&AtomicBool>,
) -> Result<Option<Store>, WatchSyncError> {
    let store_error = |e: StoreError| classify_store_error(&e);
    let dir = Path::new(&target.dir);
    snapshot_graph_source(state_dir, registry, source, preparing).map_err(store_error)?;
    let store = open_preparing_graph(state_dir, registry, target.parent.as_deref(), preparing, false).map_err(store_error)?;
    if let Some(parent) = target.parent.as_deref() {
        bring_layer_over_parent(
            vcs,
            parent_graph(registry, parent)?,
            target,
            files,
            &graph_scope_paths(vcs, dir, tree)?,
            &store,
            tree,
            options,
            cancel,
        )?;
        return Ok(Some(store));
    }
    if bring_root_to_commit(vcs, dir, &source.commit, &target.commit, &store, tree, options, cancel)? {
        return Ok(Some(store));
    }
    store.close().map_err(store_error)?;
    remove_database_files(preparing)
        .map_err(|e| WatchSyncError::Failed(format!("could not remove {}: {e}", preparing.display())))?;
    Ok(None)
}
