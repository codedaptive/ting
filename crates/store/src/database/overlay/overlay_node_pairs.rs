use persistence_kit::TypedValue;

use crate::{NodePair, Store, StoreError};

pub(super) fn overlay_node_pairs(overlay: &Store) -> Result<Vec<NodePair>, StoreError> {
    let columns = ["layer_node_id", "base_node_id"];
    let rows = overlay.rows().query_projected("layer_node_pairs", &columns, None, &[], None, None)
        .map_err(StoreError::Kit)?;
    Ok(rows.into_iter().filter_map(|row| {
        let TypedValue::Text(layer) = row.get("layer_node_id")? else { return None };
        let TypedValue::Text(base) = row.get("base_node_id")? else { return None };
        Some(NodePair { layer_node_id: layer.clone(), base_node_id: base.clone() })
    }).collect())
}
