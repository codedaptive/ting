use std::path::Path;

use super::discard_older_index::discard_older_index;
use super::graph_need::GraphNeed;
use super::layer_graph_wait::layer_graph_wait;
use super::open_pinned_chain::open_pinned_chain;
use super::own_generation_target::OwnGenerationTarget;
use super::service_shared::ServiceShared;
use ::repo_state::Vcs;
use ::store::registry::{Publication, PublishOutcome, Registry, StoreState};
use ::store::{LayeredStore, Store, StoreError};
use ::watch_sync::{classify_store_error, WatchSyncError};

pub(super) fn publish_own_generation(
    shared: &ServiceShared,
    handle: &Registry,
    vcs: &dyn Vcs,
    root: &Path,
    folder: Option<&str>,
    target: &OwnGenerationTarget,
    generation: u64,
    file: &Path,
) -> Result<Option<Store>, WatchSyncError> {
    let store_error = |e: StoreError| classify_store_error(&e);
    let below = open_pinned_chain(&shared.options.state_dir, &target.pins).map_err(store_error)?;
    let layer = LayeredStore::open(file, below).map_err(store_error)?;
    handle
        .set_generation_state(&target.key, generation, StoreState::Publishing)
        .map_err(store_error)?;
    layer.seal_generation_file().map_err(store_error)?;
    let chain: Vec<String> = match layer_graph_wait(shared, vcs, root, folder) {
        GraphNeed::Ready(identities) => identities.into_iter().rev().collect(),
        GraphNeed::Prepare(..) => Vec::new(),
        GraphNeed::Unread(message) => return Err(WatchSyncError::Failed(message)),
    };
    let current = (chain == target.nearest).then_some(layer);
    let publication = Publication::Generation { key: target.key.clone(), generation, chain };
    match handle.publish(&publication).map_err(store_error)? {
        PublishOutcome::Published => {
            discard_older_index(shared, root, folder);
            Ok(current.map(LayeredStore::into_store))
        }
        PublishOutcome::Discarded | PublishOutcome::KeptWithoutPointer => Ok(None),
    }
}
