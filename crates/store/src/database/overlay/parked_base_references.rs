use ::shared::UnresolvedReference;

use super::overlay_base::OverlayBase;
use super::shadowed_reads::ShadowedReads;
use super::visible_parked_references::visible_parked_references;
use crate::database::base::store_error::StoreError;

pub(in crate::database) fn parked_base_references(
    base: &dyn OverlayBase,
    shadow: &ShadowedReads,
) -> Result<Vec<UnresolvedReference>, StoreError> {
    visible_parked_references(shadow, || base.failed_references_unpaired())
}
