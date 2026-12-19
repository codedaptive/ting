use std::path::Path;

use super::base_claim::base_claim;
use super::layer_reusable::layer_reusable;
use super::layer_reuse_facts::LayerReuseFacts;
use super::{FOLD_IN_KEY, LAYER_SCOPE_DIGEST_KEY, OVERLAY_BUILD_KEY};
use crate::engine::scope_digest;
use crate::{INDEXED_AT_COMMIT_KEY, INDEXED_DIRTY_PATHS_KEY};
use ::repo_state::Vcs;
use ::store::schema::BASE_CONTENT_REVISION_KEY;
use ::store::{IndexCompletion, OverlayBase, Store, StoreError};

pub fn overlay_is_reusable(
    store: &Store,
    base: &dyn OverlayBase,
    vcs: &dyn Vcs,
    folder: &Path,
    syncing: bool,
) -> bool {
    reuse_facts(store, base, vcs, folder, syncing).is_ok_and(|facts| layer_reusable(&facts))
}

fn reuse_facts(
    store: &Store,
    base: &dyn OverlayBase,
    vcs: &dyn Vcs,
    folder: &Path,
    syncing: bool,
) -> Result<LayerReuseFacts, StoreError> {
    let build_mark = store.metadata(OVERLAY_BUILD_KEY)?.as_deref() == Some("1");
    let own_complete = store.own_completion()? == IndexCompletion::Complete;
    let (pin_current, stack_complete) = match store.completion() {
        Ok(completion) => (true, completion == IndexCompletion::Complete),
        Err(StoreError::StaleLayer { .. }) => (false, false),
        Err(error) => return Err(error),
    };
    let pin = store
        .own_metadata(BASE_CONTENT_REVISION_KEY)?
        .and_then(|value| value.parse::<u64>().ok());
    Ok(LayerReuseFacts {
        build_mark,
        own_complete,
        pin_current,
        base_settled: base_claim(base).is_ok_and(|claim| {
            Some(claim.pin) == pin && !(syncing && claim.job_under_way)
        }),
        stack_complete,
        own_commit_recorded: store
            .own_metadata(INDEXED_AT_COMMIT_KEY)?
            .is_some_and(|commit| !commit.is_empty()),
        folding: store.metadata(FOLD_IN_KEY)?.is_some_and(|fold| !fold.is_empty()),
        dirty_paths_recorded: store.own_metadata(INDEXED_DIRTY_PATHS_KEY)?.is_some(),
        scope_digest: store.own_metadata(LAYER_SCOPE_DIGEST_KEY)?,
        current_scope_digest: scope_digest(vcs, folder),
    })
}
