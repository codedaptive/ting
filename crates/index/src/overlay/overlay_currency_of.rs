use super::overlay_currency::OverlayCurrency;
use super::OVERLAY_BUILD_KEY;
use crate::INDEXED_AT_COMMIT_KEY;
use ::store::{IndexCompletion, LayeredStore, StoreError, SyncReads};
pub fn overlay_currency_of(layer: &LayeredStore) -> Result<OverlayCurrency, StoreError> {
    match read_currency(layer) {
        Err(StoreError::StaleLayer { .. }) => Ok(OverlayCurrency::Stale),
        answer => answer,
    }
}
fn read_currency(layer: &LayeredStore) -> Result<OverlayCurrency, StoreError> {
    if layer.metadata(OVERLAY_BUILD_KEY)?.as_deref() == Some("1") {
        return Ok(OverlayCurrency::Marked);
    }
    if layer.own_completion()? != IndexCompletion::Complete {
        return Ok(OverlayCurrency::Stale);
    }
    let commit = layer.own_metadata(INDEXED_AT_COMMIT_KEY)?.unwrap_or_default();
    if commit.is_empty() {
        return Ok(OverlayCurrency::Stale);
    }
    Ok(OverlayCurrency::Current)
}
