use std::collections::HashSet;

use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::keys::{EdgeKey, ReferenceKey};
use crate::database::query::query_mapped::query_mapped;
use crate::row::{edge_from_row, unresolved_reference_from_row};

pub(super) fn overlay_overrides(overlay: &Store) -> Result<(HashSet<EdgeKey>, HashSet<ReferenceKey>), StoreError> {
    let edges = query_mapped(overlay.rows().as_ref(), "edge_overrides", None, &[], None, edge_from_row)?;
    let references = query_mapped(
        overlay.rows().as_ref(),
        "reference_overrides",
        None,
        &[],
        None,
        unresolved_reference_from_row,
    )?;
    Ok((edges.iter().map(EdgeKey::from).collect(), references.iter().map(ReferenceKey::from).collect()))
}
