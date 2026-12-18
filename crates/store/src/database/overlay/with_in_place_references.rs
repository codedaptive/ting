use super::in_place_references::in_place_references;
use super::overlay_base::OverlayBase;
use super::shadowed_reads::ShadowedReads;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;

pub(super) fn with_in_place_references(
    overlay: &Store,
    base: &dyn OverlayBase,
    shadow: ShadowedReads,
) -> Result<ShadowedReads, StoreError> {
    let in_place = in_place_references(overlay, base, &shadow)?;
    Ok(shadow.with_in_place(in_place))
}
