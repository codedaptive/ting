use std::collections::{BTreeMap, HashSet};

use persistence_kit::TypedValue;

use super::delete_rows_with_ids::delete_rows_with_ids;
use super::insert_or_ignore::insert_or_ignore;
use super::layered_store::LayeredStore;
use crate::{NodePair, StoreError};

impl LayeredStore {
    pub fn replace_node_pairs(&self, path: &str, pairs: &[NodePair]) -> Result<usize, StoreError> {
        self.layer_transaction(|rows| {
            let base: HashSet<_> = self.base.nodes_by_file(path)?.into_iter().map(|node| node.id).collect();
            let layer: HashSet<_> = self.overlay.nodes_by_file(path)?.into_iter().map(|node| node.id).collect();
            let ids: Vec<_> = base.iter().map(String::as_str).collect();
            delete_rows_with_ids(rows, &[("layer_node_pairs", "base_node_id")], &ids)?;
            let mut inserted = 0;
            for NodePair { layer_node_id, base_node_id } in pairs {
                if layer_node_id == base_node_id || !base.contains(base_node_id) || !layer.contains(layer_node_id) {
                    continue;
                }
                let values = BTreeMap::from([
                    ("layer_node_id".into(), TypedValue::Text(layer_node_id.clone())),
                    ("base_node_id".into(), TypedValue::Text(base_node_id.clone())),
                ]);
                inserted += usize::from(insert_or_ignore(rows, "layer_node_pairs", values)?);
            }
            Ok(inserted)
        })
    }
}
