use std::collections::HashSet;

use super::overlay_edge_overrides::overlay_edge_overrides;
use super::overlay_reference_overrides::overlay_reference_overrides;
use crate::database::keys::{EdgeKey, ReferenceKey};
use crate::{Store, StoreError};

pub(super) fn overlay_overrides(overlay: &Store) -> Result<(HashSet<EdgeKey>, HashSet<ReferenceKey>), StoreError> {
    Ok((overlay_edge_overrides(overlay)?, overlay_reference_overrides(overlay)?))
}
