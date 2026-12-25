use persistence_kit::RowStore;

use super::overlay_base::OverlayBase;
use super::override_rows::OverrideRows;
use crate::layer_file::OverrideCause;
use crate::{EdgeKey, StoreError};

pub(in crate::database) fn hide_unpaired_below(
    rows: &dyn RowStore,
    base: &dyn OverlayBase,
    unpaired: &[&str],
    hidden: &dyn Fn(&str) -> bool,
) -> Result<(), StoreError> {
    let ids: Vec<&str> = unpaired.iter().copied().filter(|id| hidden(id)).collect();
    for edge in base.edges_into(&ids, &[])? {
        if !hidden(&edge.source) {
            OverrideRows::edge(&EdgeKey::from(&edge)).hide_for(rows, &OverrideCause::UnpairedNode(edge.target.clone()))?;
        }
    }
    Ok(())
}
