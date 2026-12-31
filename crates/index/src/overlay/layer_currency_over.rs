use super::layer_base_chain_key::LAYER_BASE_CHAIN_KEY;
use super::layer_base_commit_key::LAYER_BASE_COMMIT_KEY;
use super::{layer_base_moved, layer_commit_moved, overlay_currency_of, ClaimedBase, OverlayCurrency};
use ::store::{LayeredStore, StoreError};

pub fn layer_currency_over(layer: &LayeredStore, claim: &ClaimedBase) -> Result<OverlayCurrency, StoreError> {
    let currency = overlay_currency_of(layer)?;
    if currency != OverlayCurrency::Current {
        return Ok(currency);
    }
    match parent_moved(layer, claim) {
        Ok(true) | Err(StoreError::StaleLayer { .. }) => Ok(OverlayCurrency::Stale),
        Ok(false) => Ok(currency),
        Err(error) => Err(error),
    }
}

fn parent_moved(layer: &LayeredStore, claim: &ClaimedBase) -> Result<bool, StoreError> {
    Ok(layer_base_moved(layer.own_metadata(LAYER_BASE_CHAIN_KEY)?.as_deref(), &claim.chain)
        || layer_commit_moved(layer.own_metadata(LAYER_BASE_COMMIT_KEY)?.as_deref(), &claim.commit))
}
