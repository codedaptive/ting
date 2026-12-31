use std::path::Path;

use super::own_generation_inputs::own_generation_inputs;
use super::own_generation_record::own_generation_record;
use super::pinned_graphs::pinned_graphs;
use ::repo_state::Vcs;
use ::store::identity::IdentityRecord;
use ::store::registry::{GenerationRecord, OwnLayerKey, RegistryState};
use ::watch_sync::{classify_store_error, WatchSyncError};

pub(super) fn held_generation_identity(
    vcs: &dyn Vcs,
    root: &Path,
    registry: &RegistryState,
    key: &OwnLayerKey,
    current: &GenerationRecord,
) -> Result<IdentityRecord, WatchSyncError> {
    let pins = pinned_graphs(registry, &current.pins).map_err(|e| classify_store_error(&e))?;
    Ok(own_generation_record(key, current.generation, own_generation_inputs(vcs, root)?, &pins))
}
