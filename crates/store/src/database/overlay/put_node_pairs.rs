use std::collections::{BTreeMap, HashSet};

use persistence_kit::{RowStore, TypedValue};

use super::delete_rows_with_ids::delete_rows_with_ids;
use super::hide_unpaired_below::hide_unpaired_below;
use super::insert_or_ignore::insert_or_ignore;
use super::overlay_base::OverlayBase;
use super::override_rows::OverrideRows;
use crate::layer_file::OverrideCause;
use crate::{NodePair, StoreError};

pub(in crate::database) fn put_node_pairs(
    rows: &dyn RowStore,
    base: &dyn OverlayBase,
    below: &HashSet<String>,
    layer: &HashSet<String>,
    pairs: &[NodePair],
    hidden: &dyn Fn(&str) -> bool,
) -> Result<usize, StoreError> {
    let ids: Vec<_> = below.iter().map(String::as_str).collect();
    delete_rows_with_ids(rows, &[("layer_node_pairs", "base_node_id")], &ids)?;
    let mut inserted = 0;
    let mut paired = HashSet::new();
    for NodePair { layer_node_id, base_node_id } in pairs {
        if layer_node_id == base_node_id || !below.contains(base_node_id) || !layer.contains(layer_node_id) {
            continue;
        }
        let values = BTreeMap::from([
            ("layer_node_id".into(), TypedValue::Text(layer_node_id.clone())),
            ("base_node_id".into(), TypedValue::Text(base_node_id.clone())),
        ]);
        if insert_or_ignore(rows, "layer_node_pairs", values)? {
            inserted += 1;
            paired.insert(base_node_id.as_str());
        }
    }
    let (settled, unpaired): (Vec<&str>, Vec<&str>) =
        ids.into_iter().partition(|id| paired.contains(id) || layer.contains(*id));
    let causes: Vec<_> = settled.into_iter().map(|id| OverrideCause::UnpairedNode(id.to_owned())).collect();
    OverrideRows::drop_causes(rows, &causes)?;
    hide_unpaired_below(rows, base, &unpaired, hidden)?;
    Ok(inserted)
}
