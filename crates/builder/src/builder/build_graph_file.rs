use std::collections::BTreeMap;
use std::path::Path;
use std::sync::atomic::AtomicBool;

use super::copy_graph_over_moved_parent::copy_graph_over_moved_parent;
use super::copy_graph_to_commit::copy_graph_to_commit;
use super::graph_from_nothing::graph_from_nothing;
use super::newest_graph_source::newest_graph_source;
use super::service_shared::ServiceShared;
use crate::GraphTarget;
use ::index::IndexOptions;
use ::repo_state::Vcs;
use ::store::registry::{Registry, RegistryState, StoreState};
use ::store::{Store, StoreError};
use ::watch_sync::{classify_store_error, WatchSyncError};

#[allow(clippy::too_many_arguments)]
pub(super) fn build_graph_file(
    shared: &ServiceShared,
    handle: &Registry,
    id: &str,
    job_id: i64,
    vcs: &dyn Vcs,
    target: &GraphTarget,
    root_from_nothing: bool,
    registry: &RegistryState,
    preparing: &Path,
    tree: &Path,
    files: &BTreeMap<String, String>,
    options: &IndexOptions,
    cancel: Option<&AtomicBool>,
) -> Result<Store, WatchSyncError> {
    let copied = match newest_graph_source(registry, target) {
        Some(source) if !root_from_nothing && held_source(handle, job_id, source.graph_id)? => {
            let state_dir = shared.options.state_dir.as_path();
            let copy = if source.parent == target.parent { copy_graph_to_commit } else { copy_graph_over_moved_parent };
            copy(state_dir, vcs, target, registry, source, preparing, tree, files, options, cancel)?
        }
        _ => None,
    };
    match copied {
        Some(store) => Ok(store),
        None => graph_from_nothing(shared, id, vcs, target, registry, preparing, tree, files, options, cancel),
    }
}

fn held_source(registry: &Registry, job_id: i64, graph_id: i64) -> Result<bool, WatchSyncError> {
    match registry.hold_graph(job_id, graph_id) {
        Ok(()) => {}
        Err(StoreError::NotInRegistry { .. }) => return Ok(false),
        Err(error) => return Err(classify_store_error(&error)),
    }
    Ok(registry
        .read()
        .map_err(|error| classify_store_error(&error))?
        .graphs
        .iter()
        .any(|graph| graph.graph_id == graph_id && graph.state == StoreState::Published))
}
