use std::collections::HashSet;

use crate::database::keys::EdgeKey;
use crate::database::query::query_mapped::query_mapped;
use crate::row::edge_from_row;
use crate::{Store, StoreError};

pub(super) fn overlay_edge_overrides(overlay: &Store) -> Result<HashSet<EdgeKey>, StoreError> {
    let rows = query_mapped(overlay.rows().as_ref(), "edge_overrides", None, &[], None, edge_from_row)?;
    Ok(rows.iter().map(EdgeKey::from).collect())
}
