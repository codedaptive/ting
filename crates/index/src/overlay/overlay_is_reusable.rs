use std::path::Path;

use super::base_claim::base_claim;
use super::layer_currency::layer_currency;
use super::layer_reusable::layer_reusable;
use super::layer_reuse_facts::LayerReuseFacts;
use super::{OverlayCurrency, LAYER_SCOPE_DIGEST_KEY};
use crate::engine::scope_digest;
use crate::INDEXED_DIRTY_PATHS_KEY;
use ::repo_state::Vcs;
use ::store::schema::{BASE_CONTENT_EPOCH_KEY, BASE_CONTENT_REVISION_KEY, CONTENT_EPOCH_KEY};
use ::store::{IndexCompletion, OverlayBase, Store, StoreError};

pub fn overlay_is_reusable(
    store: &Store,
    base: &dyn OverlayBase,
    vcs: &dyn Vcs,
    folder: &Path,
    syncing: bool,
) -> bool {
    reuse_facts(store, base, syncing)
        .is_ok_and(|facts| layer_reusable(&facts, &|| scope_digest(vcs, folder)))
}

fn reuse_facts(
    store: &Store,
    base: &dyn OverlayBase,
    syncing: bool,
) -> Result<LayerReuseFacts, StoreError> {
    let current = layer_currency(store)? == OverlayCurrency::Current;
    let (pin_current, stack_complete) = match store.completion() {
        Ok(completion) => (true, completion == IndexCompletion::Complete),
        Err(StoreError::StaleLayer { .. }) => (false, false),
        Err(error) => return Err(error),
    };
    let pin = store
        .own_metadata(BASE_CONTENT_REVISION_KEY)?
        .and_then(|value| value.parse::<u64>().ok());
    Ok(LayerReuseFacts {
        current,
        pin_current,
        base_settled: base_claim(base).is_ok_and(|claim| {
            Some(claim.pin) == pin && !(syncing && claim.job_under_way)
        }),
        base_epoch: base.metadata(CONTENT_EPOCH_KEY)?,
        pinned_epoch: store.own_metadata(BASE_CONTENT_EPOCH_KEY)?,
        stack_complete,
        dirty_paths_recorded: store.own_metadata(INDEXED_DIRTY_PATHS_KEY)?.is_some(),
        scope_digest: store.own_metadata(LAYER_SCOPE_DIGEST_KEY)?,
    })
}
