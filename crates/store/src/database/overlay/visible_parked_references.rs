use ::shared::UnresolvedReference;

use super::shadowed_reads::ShadowedReads;
use crate::database::base::StoreError;

pub(super) fn visible_parked_references(
    shadow: &ShadowedReads,
    read: impl FnOnce() -> Result<Vec<UnresolvedReference>, StoreError>,
) -> Result<Vec<UnresolvedReference>, StoreError> {
    let mut parked = read()?;
    parked.retain(|reference| {
        !shadow.hides_reference(reference)
            && !reference.file_path.as_deref().is_some_and(|path| shadow.hides_content(path))
    });
    parked.sort_by_key(|reference| reference.row_id);
    Ok(parked)
}
