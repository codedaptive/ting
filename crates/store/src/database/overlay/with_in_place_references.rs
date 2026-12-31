use persistence_kit::{Column, StoragePredicate};

use super::in_place_references::in_place_references;
use super::overlay_base::OverlayBase;
use super::shadowed_reads::ShadowedReads;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;

pub(super) fn with_in_place_references(
    overlay: &Store,
    base: &dyn OverlayBase,
    mut shadow: ShadowedReads,
) -> Result<ShadowedReads, StoreError> {
    let mut groups = std::mem::take(&mut shadow.base_groups);
    let pairs = in_place_references(
        overlay.rows().as_ref(),
        base,
        &shadow,
        &StoragePredicate::IsNotNull(Column::new("unresolved_refs", "copy_ordinal")),
        |key| shadow.reference_overrides.contains(key),
        &mut groups,
    )?;
    shadow.base_groups = groups;
    Ok(shadow.with_in_place(pairs.into_iter().collect()))
}
