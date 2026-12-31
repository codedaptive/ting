use std::collections::BTreeMap;
use std::path::Path;
use std::sync::atomic::AtomicBool;

use super::bring_layer_over_parent::bring_layer_over_parent;
use super::graph_chain::graph_chain;
use super::graph_scope_paths::graph_scope_paths;
use super::open_graph_chain::open_graph_chain;
use super::parent_graph::parent_graph;
use super::parent_graph_commit::parent_graph_commit;
use super::snapshot_graph_source::snapshot_graph_source;
use crate::GraphTarget;
use ::index::overlay::{catch_up_graph_copy, GraphCatchUp, GraphMove};
use ::index::IndexOptions;
use ::repo_state::{commit_files, Revision, Vcs};
use ::store::location::remove_database_files;
use ::store::registry::{GraphRecord, RegistryState};
use ::store::{LayeredStore, Store, StoreBatch, StoreError};
use ::watch_sync::{classify_store_error, WatchSyncError};

#[allow(clippy::too_many_arguments)]
pub(super) fn copy_graph_over_moved_parent(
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
    let (Some(parent_then), Some(parent_now)) = (source.parent.as_deref(), target.parent.as_deref()) else {
        return Ok(None);
    };
    let store_error = |e: StoreError| classify_store_error(&e);
    let dir = Path::new(&target.dir);
    let parent = parent_graph(registry, parent_now)?;
    let commit_now = parent.commit.as_str();
    let blobs_now = commit_files(vcs, dir, &Revision(commit_now.into()))
        .map_err(|e| WatchSyncError::Failed(format!("could not list the parent graph's commit {commit_now}: {e}")))?;
    let Some(blobs_then) = parent_graph_commit(registry, parent_then)
        .ok()
        .and_then(|commit| commit_files(vcs, dir, &Revision(commit.into())).ok())
    else {
        return Ok(None);
    };
    let Ok(chain_then) = graph_chain(&registry.graphs, parent_then) else {
        return Ok(None);
    };
    let Ok(below_then) = open_graph_chain(state_dir, registry, parent_then) else {
        return Ok(None);
    };
    let chain_now = graph_chain(&registry.graphs, parent_now)?;
    let below_now = open_graph_chain(state_dir, registry, parent_now).map_err(store_error)?;
    let in_scope = graph_scope_paths(vcs, dir, tree)?;
    snapshot_graph_source(state_dir, registry, source, preparing).map_err(store_error)?;
    let layer = LayeredStore::open(preparing, below_now.clone()).map_err(store_error)?;
    let revision = below_now.content_revision().map_err(store_error)?;
    layer.write_batch_pinned(&StoreBatch::default(), revision).map_err(store_error)?;
    let store = layer.into_store();
    let graph_move = GraphMove {
        below_then: below_then.as_ref(),
        below_now: below_now.as_ref(),
        chain_then: &chain_then,
        chain_now: &chain_now,
        blobs_then: &blobs_then,
        blobs_now: &blobs_now,
        blobs_own: files,
        tree,
        in_scope: &in_scope,
    };
    let store = match catch_up_graph_copy(&store, &graph_move, options, cancel).map_err(store_error)? {
        GraphCatchUp::Caught => store,
        GraphCatchUp::Stopped => {
            return Err(WatchSyncError::Failed(format!(
                "the graph copy {} was stopped while it caught up over its moved parent",
                preparing.display()
            )));
        }
        GraphCatchUp::BuildAgain => {
            store.close().map_err(store_error)?;
            remove_database_files(preparing)
                .map_err(|e| WatchSyncError::Failed(format!("could not remove {}: {e}", preparing.display())))?;
            LayeredStore::create(preparing, below_now).map_err(store_error)?.into_store()
        }
    };
    bring_layer_over_parent(vcs, parent, target, files, &in_scope, &store, tree, options, cancel)?;
    Ok(Some(store))
}
