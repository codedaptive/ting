use std::collections::BTreeSet;

use persistence_kit::RowStore;

use super::hidden_base_edge_keys::hidden_base_edge_keys;
use super::hide_base_edge::hide_base_edge;
use super::overlay_base::OverlayBase;
use super::shadowed_reads::ShadowedReads;
use super::visible_base_edge_keys::visible_base_edge_keys;
use crate::database::base::store_error::StoreError;
use crate::database::keys::{EdgeKey, HideCauses};
use crate::database::writes::delete_edge_rows_by_key::delete_edge_rows_by_key;

pub(in crate::database) fn delete_merged_edges(
    rows: &dyn RowStore,
    base: &dyn OverlayBase,
    shadow: &ShadowedReads,
    keys: &[EdgeKey],
    causes: &HideCauses<EdgeKey>,
) -> Result<usize, StoreError> {
    let mut shown = visible_base_edge_keys(base, shadow, keys.iter().map(|key| key.source.as_str()))?;
    let none = BTreeSet::new();
    let mut removed = 0;
    for key in keys {
        let in_overlay = delete_edge_rows_by_key(rows, std::slice::from_ref(key))? > 0;
        let in_base = shown.remove(key);
        if let Some(below) = &in_base {
            hide_base_edge(rows, below, causes.get(key).unwrap_or(&none))?;
        }
        removed += usize::from(in_overlay || in_base.is_some());
    }
    for (key, key_causes) in causes.iter().filter(|(_, key_causes)| !key_causes.is_empty()) {
        for below in hidden_base_edge_keys(shadow, key) {
            hide_base_edge(rows, &below, key_causes)?;
        }
    }
    Ok(removed)
}
