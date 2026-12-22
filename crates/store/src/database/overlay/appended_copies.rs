use std::collections::HashSet;

use persistence_kit::{Column, StoragePredicate, TypedValue};

use super::in_place_references::in_place_references;
use super::overlay_base::OverlayBase;
use super::shadowed_reads::ShadowedReads;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::keys::ReferenceKey;

pub(super) fn appended_copies(
    overlay: &Store,
    base: &dyn OverlayBase,
    mut shadow: ShadowedReads,
    after: i64,
    keys: HashSet<ReferenceKey>,
) -> Result<ShadowedReads, StoreError> {
    shadow.reference_overrides.extend(keys);
    let mut groups = std::mem::take(&mut shadow.base_groups);
    let predicate = StoragePredicate::And(vec![
        StoragePredicate::Gt(Column::new("unresolved_refs", "id"), TypedValue::Int(after)),
        StoragePredicate::IsNotNull(Column::new("unresolved_refs", "copy_ordinal")),
    ]);
    let pairs = in_place_references(
        overlay.rows().as_ref(),
        base,
        &shadow,
        &predicate,
        |key| shadow.reference_overrides.contains(key),
        &mut groups,
    )?;
    shadow.base_groups = groups;
    shadow.extend_in_place(pairs);
    Ok(shadow)
}
