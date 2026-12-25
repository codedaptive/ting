use std::collections::{BTreeMap, HashSet};

use persistence_kit::{RowStore, TypedValue};

use super::delete_rows_with_ids::delete_rows_with_ids;
use super::insert_or_ignore::insert_or_ignore;
use super::override_rows::OverrideRows;
use crate::layer_file::OverrideCause;
use crate::{NodePair, StoreError};

pub(in crate::database) fn put_node_pairs(
    rows: &dyn RowStore,
    below: &HashSet<String>,
    layer: &HashSet<String>,
    pairs: &[NodePair],
) -> Result<usize, StoreError> {
    let ids: Vec<_> = below.iter().map(String::as_str).collect();
    delete_rows_with_ids(rows, &[("layer_node_pairs", "base_node_id")], &ids)?;
    let mut inserted = 0;
    let mut settled = Vec::new();
    for NodePair { layer_node_id, base_node_id } in pairs {
        if layer_node_id == base_node_id || !below.contains(base_node_id) || !layer.contains(layer_node_id) {
            continue;
        }
        settled.push(OverrideCause::UnpairedNode(base_node_id.clone()));
        let values = BTreeMap::from([
            ("layer_node_id".into(), TypedValue::Text(layer_node_id.clone())),
            ("base_node_id".into(), TypedValue::Text(base_node_id.clone())),
        ]);
        inserted += usize::from(insert_or_ignore(rows, "layer_node_pairs", values)?);
    }
    OverrideRows::drop_causes(rows, &settled)?;
    Ok(inserted)
}
