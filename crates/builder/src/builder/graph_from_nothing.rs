use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::atomic::AtomicBool;

use super::bring_layer_over_parent::bring_layer_over_parent;
use super::job_cold_reservation::JobColdReservation;
use super::open_preparing_graph::open_preparing_graph;
use super::parent_graph::parent_graph;
use super::service_shared::ServiceShared;
use super::sync_tree_paths::sync_tree_paths;
use crate::GraphTarget;
use ::index::{index_repo, ColdReservations, IndexOptions, NoSearchSink, COLD_BUILD_FILES_PER_BATCH};
use ::repo_state::{repository_rule_files, tree_scope, ScopeVerdict, Vcs};
use ::store::registry::RegistryState;
use ::store::Store;
use ::watch_sync::{classify_store_error, WatchSyncError};

#[allow(clippy::too_many_arguments)]
pub(super) fn graph_from_nothing(
    shared: &ServiceShared,
    id: &str,
    vcs: &dyn Vcs,
    target: &GraphTarget,
    registry: &RegistryState,
    preparing: &Path,
    tree: &Path,
    files: &BTreeMap<String, String>,
    options: &IndexOptions,
    cancel: Option<&AtomicBool>,
) -> Result<Store, WatchSyncError> {
    let state_dir = shared.options.state_dir.as_path();
    let store = open_preparing_graph(state_dir, registry, target.parent.as_deref(), preparing, true)
        .map_err(|e| classify_store_error(&e))?;
    match target.parent.as_deref() {
        Some(parent) => {
            let parent = parent_graph(registry, parent)?;
            bring_layer_over_parent(vcs, parent, target, files, &store, tree, options, cancel)?;
        }
        None => {
            build_root_graph(shared, id, &store, tree, options, cancel)?;
            let excluded = excluded_by_repository_rules(vcs, Path::new(&target.dir), tree, files, options)?;
            sync_tree_paths(vcs, Path::new(&target.dir), &store, tree, &excluded, options, cancel)?;
        }
    }
    Ok(store)
}

fn build_root_graph(
    shared: &ServiceShared,
    id: &str,
    store: &Store,
    tree: &Path,
    options: &IndexOptions,
    cancel: Option<&AtomicBool>,
) -> Result<(), WatchSyncError> {
    let reservation = JobColdReservation { book: &shared.cold_reservations, id };
    let options = IndexOptions {
        files_per_batch: COLD_BUILD_FILES_PER_BATCH,
        cold_reservations: Some(&reservation),
        ..options.clone()
    };
    let built = index_repo(tree, store, &options, &mut NoSearchSink, &mut |_| {}, cancel);
    reservation.release();
    let built = built.map_err(|e| classify_store_error(&e))?;
    if built.cancelled || !built.success {
        return Err(WatchSyncError::Failed(format!("the root graph build of {} did not finish", tree.display())));
    }
    Ok(())
}

fn excluded_by_repository_rules(
    vcs: &dyn Vcs,
    dir: &Path,
    tree: &Path,
    files: &BTreeMap<String, String>,
    options: &IndexOptions,
) -> Result<BTreeSet<String>, WatchSyncError> {
    let rules = repository_rule_files(vcs, dir)
        .map_err(|e| WatchSyncError::Failed(format!("could not read the rule files of {}: {e}", dir.display())))?;
    let scan = options.scan.clone().unwrap_or_default();
    let with_rules = tree_scope(&rules, tree, &scan);
    let tree_only = tree_scope(&[], tree, &scan);
    let ignored = |scope, path: &str| ScopeVerdict::of(path, tree, Some(&scan.overrides), scope) == ScopeVerdict::Ignored;
    Ok(files.keys().filter(|path| ignored(&with_rules, path.as_str()) && !ignored(&tree_only, path.as_str())).cloned().collect())
}
