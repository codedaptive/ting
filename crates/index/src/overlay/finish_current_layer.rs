use std::path::Path;

use super::finish_layer::finish_layer;
use super::identity_is_recorded::identity_is_recorded;
use super::{OverlayError, REQUIRED_CHAIN_KEY};
use crate::IndexOptions;
use ::repo_state::{choose_required_chain, RequiredChain, Vcs};
use ::store::{Store, StoreBatch, StoreError};

pub(super) fn finish_current_layer(
    handle: &Store,
    vcs: &dyn Vcs,
    root: &Path,
    options: &IndexOptions,
    metadata: &[(&str, &str)],
    begun: bool,
    stamp: i64,
) -> Result<(), OverlayError> {
    let text = handle.own_metadata(REQUIRED_CHAIN_KEY).map_err(OverlayError::Store)?;
    let recorded = text.as_deref().and_then(RequiredChain::from_record);
    let required_chain =
        options.required_chain.clone().or_else(|| choose_required_chain(vcs, root, recorded.as_ref()).ok());
    let held = handle.recorded_identity().map_err(OverlayError::Store)?;
    if begun || !identity_is_recorded(options.identity.as_ref(), held.as_ref()) {
        let options = IndexOptions { required_chain, ..options.clone() };
        return finish_layer(handle, &options, metadata, &[], stamp);
    }
    let chain = required_chain.as_ref().map(RequiredChain::to_record);
    let mut metadata = metadata.to_vec();
    metadata.extend(chain.as_deref().map(|chain| (REQUIRED_CHAIN_KEY, chain)));
    if !all_stored(handle, &metadata).map_err(OverlayError::Store)? {
        handle
            .write_batch_with_metadata(&StoreBatch::default(), &metadata, stamp)
            .map_err(OverlayError::Store)?;
    }
    Ok(())
}

fn all_stored(handle: &Store, metadata: &[(&str, &str)]) -> Result<bool, StoreError> {
    for (key, value) in metadata {
        if handle.own_metadata(key)?.as_deref() != Some(*value) {
            return Ok(false);
        }
    }
    Ok(true)
}
