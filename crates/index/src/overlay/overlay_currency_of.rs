use super::layer_currency::layer_currency;
use super::OverlayCurrency;
use ::store::{LayeredStore, StoreError};

pub fn overlay_currency_of(layer: &LayeredStore) -> Result<OverlayCurrency, StoreError> {
    layer_currency(layer)
}
