use std::path::Path;

use super::{OverlayError, REQUIRED_CHAIN_KEY};
use crate::{now_ms, IndexOptions, SyncResult};
use ::repo_state::{choose_required_chain, RequiredChain, Vcs};
use ::store::Store;

pub(super) fn record_required_chain(
    handle: &Store,
    result: Option<&SyncResult>,
    vcs: &dyn Vcs,
    folder: &Path,
    options: &IndexOptions,
) -> Result<(), OverlayError> {
    if !result.is_some_and(|result| result.success && !result.cancelled) {
        return Ok(());
    }
    let text = handle.own_metadata(REQUIRED_CHAIN_KEY).map_err(OverlayError::Store)?;
    let record = match &options.required_chain {
        Some(chain) => chain.to_record(),
        None => {
            let recorded = text.as_deref().and_then(RequiredChain::from_record);
            let Ok(chosen) = choose_required_chain(vcs, folder, recorded.as_ref()) else {
                return Ok(());
            };
            chosen.to_record()
        }
    };
    if text.as_ref() != Some(&record) {
        handle.set_metadata(REQUIRED_CHAIN_KEY, &record, now_ms()).map_err(OverlayError::Store)?;
    }
    Ok(())
}
