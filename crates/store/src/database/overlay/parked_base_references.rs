use ::shared::UnresolvedReference;

use super::overlay_base::OverlayBase;
use super::shadowed_reads::ShadowedReads;
use crate::database::base::store_error::StoreError;

pub(in crate::database) fn parked_base_references(
    base: &dyn OverlayBase,
    shadow: &ShadowedReads,
) -> Result<Vec<UnresolvedReference>, StoreError> {
    let mut parked = base.failed_references_unpaired()?;
    parked.retain(|reference| {
        !shadow.hides_reference(reference)
            && !reference.file_path.as_deref().is_some_and(|path| shadow.hides_content(path))
    });
    parked.sort_by_key(|reference| reference.row_id);
    Ok(parked)
}
