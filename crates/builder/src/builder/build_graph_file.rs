use std::collections::BTreeMap;
use std::path::Path;
use std::sync::atomic::AtomicBool;

use super::copy_graph_to_commit::copy_graph_to_commit;
use super::graph_from_nothing::graph_from_nothing;
use super::newest_graph_source::newest_graph_source;
use super::service_shared::ServiceShared;
use crate::GraphTarget;
use ::index::IndexOptions;
use ::repo_state::Vcs;
use ::store::registry::RegistryState;
use ::store::Store;
use ::watch_sync::WatchSyncError;

#[allow(clippy::too_many_arguments)]
pub(super) fn build_graph_file(
    shared: &ServiceShared,
    id: &str,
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
    let state_dir = shared.options.state_dir.as_path();
    let source = newest_graph_source(registry, target).filter(|_| !root_from_nothing);
    if let Some(source) = source.filter(|source| source.parent == target.parent) {
        let copied = copy_graph_to_commit(state_dir, vcs, target, registry, source, preparing, tree, files, options, cancel)?;
        if let Some(store) = copied {
            return Ok(store);
        }
    }
    graph_from_nothing(shared, id, vcs, target, registry, preparing, tree, files, options, cancel)
}
