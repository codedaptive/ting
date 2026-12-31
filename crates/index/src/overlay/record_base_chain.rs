use super::layer_base_chain_key::LAYER_BASE_CHAIN_KEY;
use super::OverlayError;
use crate::{now_ms, SyncResult};
use ::store::Store;

pub(super) fn record_base_chain(handle: &Store, result: Option<&SyncResult>, chain: &str) -> Result<(), OverlayError> {
    if result.is_some_and(|result| result.success && !result.cancelled) {
        handle.set_metadata(LAYER_BASE_CHAIN_KEY, chain, now_ms()).map_err(OverlayError::Store)?;
    }
    Ok(())
}
