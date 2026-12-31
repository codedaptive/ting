use std::collections::HashSet;

use persistence_kit::RowStore;

use super::copy_base_references::copy_base_references;
use super::overlay_base::OverlayBase;
use super::shadowed_reads::ShadowedReads;
use super::visible_base_references::visible_base_references;
use crate::database::base::store_error::StoreError;
use crate::database::keys::{HideCauses, ReferenceKey};

pub(in crate::database) fn copy_base_key_groups(
    rows: &dyn RowStore,
    base: &dyn OverlayBase,
    shadow: &ShadowedReads,
    keys: &[ReferenceKey],
    causes: &HideCauses<ReferenceKey>,
) -> Result<usize, StoreError> {
    let mut copied = 0;
    for key in keys {
        let visible = visible_base_references(base, shadow, key)?;
        let failed: HashSet<i64> = base
            .failed_references_from_nodes(&[key.from_node_id.as_str()], &[key.reference_kind])?
            .into_iter()
            .filter_map(|reference| reference.row_id)
            .collect();
        copied += copy_base_references(
            rows,
            &visible,
            |reference| reference.row_id.is_some_and(|id| failed.contains(&id)),
            |hidden| causes.get(hidden).cloned().unwrap_or_default(),
        )?;
    }
    Ok(copied)
}
