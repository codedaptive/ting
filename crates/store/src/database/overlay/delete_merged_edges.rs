use std::sync::atomic::AtomicBool;

use persistence_kit::RowStore;

use super::hide_base_edge::hide_base_edge;
use super::overlay_base::OverlayBase;
use super::shadowed_reads::ShadowedReads;
use super::visible_base_edge_keys::visible_base_edge_keys;
use crate::database::base::store_error::StoreError;
use crate::database::keys::EdgeKey;
use crate::database::writes::delete_edge_rows_by_key::delete_edge_rows_by_key;

use crate::database::writes::StopOutcome;

pub(in crate::database) fn delete_merged_edges(
    rows: &dyn RowStore,
    base: &dyn OverlayBase,
    shadow: &ShadowedReads,
    keys: &[EdgeKey],
    stop: Option<&AtomicBool>,
) -> Result<StopOutcome<usize>, StoreError> {
    let mut shown = visible_base_edge_keys(base, shadow, keys.iter().map(|key| key.source.as_str()))?;
    let mut removed = 0;
    for key in keys {
        let in_overlay = delete_edge_rows_by_key(rows, std::slice::from_ref(key))? > 0;
        let in_base = shown.remove(key);
        if in_base {
            hide_base_edge(rows, key)?;
        }
        removed += usize::from(in_overlay || in_base);
        if shared::stop_requested(stop) {
            return Ok(StopOutcome { value: removed, stopped: true });
        }
    }
    Ok(StopOutcome { value: removed, stopped: false })
}
