use super::layered_store::LayeredStore;
use super::put_node_pairs::put_node_pairs;
use crate::{NodePair, StoreError};

impl LayeredStore {
    pub fn replace_node_pairs(&self, path: &str, pairs: &[NodePair]) -> Result<usize, StoreError> {
        self.layer_transaction(|rows| {
            let below = self.base.nodes_by_file(path)?.into_iter().map(|node| node.id).collect();
            let layer = self.overlay.nodes_by_file(path)?.into_iter().map(|node| node.id).collect();
            put_node_pairs(rows, &below, &layer, pairs)
        })
    }
}
