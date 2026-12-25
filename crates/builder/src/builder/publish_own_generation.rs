use std::path::Path;

use super::graph_need::GraphNeed;
use super::layer_graph_wait::layer_graph_wait;
use super::open_pinned_chain::open_pinned_chain;
use super::own_generation_target::OwnGenerationTarget;
use super::service_shared::ServiceShared;
use ::repo_state::Vcs;
use ::store::registry::{Publication, PublishOutcome, StoreState};
use ::store::{LayeredStore, Store, StoreError};

pub(super) fn publish_own_generation(
    shared: &ServiceShared,
    vcs: &dyn Vcs,
    root: &Path,
    folder: Option<&str>,
    target: &OwnGenerationTarget,
    generation: u64,
    file: &Path,
) -> Result<Option<Store>, StoreError> {
    let layer = LayeredStore::open(file, open_pinned_chain(&shared.options.state_dir, &target.pins)?)?;
    shared.registry.set_generation_state(&target.key, generation, StoreState::Publishing)?;
    layer.seal_generation_file()?;
    let chain: Vec<String> = match layer_graph_wait(shared, vcs, root, folder) {
        GraphNeed::Ready(identities) => identities.into_iter().rev().collect(),
        GraphNeed::Prepare(..) => Vec::new(),
    };
    let current = (chain == target.nearest).then_some(layer);
    let publication = Publication::Generation { key: target.key.clone(), generation, chain };
    match shared.registry.publish(&publication)? {
        PublishOutcome::Published => Ok(current.map(LayeredStore::into_store)),
        PublishOutcome::Discarded | PublishOutcome::KeptWithoutPointer => Ok(None),
    }
}
