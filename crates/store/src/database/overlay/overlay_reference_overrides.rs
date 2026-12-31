use std::collections::HashSet;

use crate::database::keys::ReferenceKey;
use crate::database::query::query_mapped::query_mapped;
use crate::row::unresolved_reference_from_row;
use crate::{Store, StoreError};

pub(super) fn overlay_reference_overrides(overlay: &Store) -> Result<HashSet<ReferenceKey>, StoreError> {
    let rows = query_mapped(
        overlay.rows().as_ref(),
        "reference_overrides",
        None,
        &[],
        None,
        unresolved_reference_from_row,
    )?;
    Ok(rows.iter().map(ReferenceKey::from).collect())
}
