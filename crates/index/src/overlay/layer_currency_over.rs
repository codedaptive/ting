use super::layer_base_chain_key::LAYER_BASE_CHAIN_KEY;
use super::{layer_base_moved, overlay_currency_of, ClaimedBase, OverlayCurrency};
use ::store::{LayeredStore, StoreError};

pub fn layer_currency_over(layer: &LayeredStore, claim: &ClaimedBase) -> Result<OverlayCurrency, StoreError> {
    let currency = overlay_currency_of(layer)?;
    if currency != OverlayCurrency::Current {
        return Ok(currency);
    }
    match layer.own_metadata(LAYER_BASE_CHAIN_KEY) {
        Ok(recorded) if layer_base_moved(recorded.as_deref(), &claim.chain) => Ok(OverlayCurrency::Stale),
        Ok(_) => Ok(currency),
        Err(StoreError::StaleLayer { .. }) => Ok(OverlayCurrency::Stale),
        Err(error) => Err(error),
    }
}
