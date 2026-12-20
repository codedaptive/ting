use super::layer_currency_reads::LayerCurrencyReads;
use super::{OverlayCurrency, FOLD_IN_KEY, OVERLAY_BUILD_KEY};
use crate::INDEXED_AT_COMMIT_KEY;
use ::store::{IndexCompletion, StoreError};

pub(crate) fn layer_currency<R: LayerCurrencyReads + ?Sized>(
    layer: &R,
) -> Result<OverlayCurrency, StoreError> {
    match read_currency(layer) {
        Err(StoreError::StaleLayer { .. }) => Ok(OverlayCurrency::Stale),
        answer => answer,
    }
}

fn read_currency<R: LayerCurrencyReads + ?Sized>(layer: &R) -> Result<OverlayCurrency, StoreError> {
    if layer.metadata(OVERLAY_BUILD_KEY)?.as_deref() == Some("1") {
        return Ok(OverlayCurrency::Marked);
    }
    if layer.own_completion()? != IndexCompletion::Complete {
        return Ok(OverlayCurrency::Stale);
    }
    let commit = layer.own_metadata(INDEXED_AT_COMMIT_KEY)?.unwrap_or_default();
    let fold = layer.metadata(FOLD_IN_KEY)?.unwrap_or_default();
    if commit.is_empty() || !fold.is_empty() {
        return Ok(OverlayCurrency::Stale);
    }
    Ok(OverlayCurrency::Current)
}
