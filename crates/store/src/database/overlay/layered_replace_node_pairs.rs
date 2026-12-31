use super::layered_store::LayeredStore;
use super::put_node_pairs::put_node_pairs;
use crate::{NodePair, StoreError};

impl LayeredStore {
    pub fn replace_node_pairs(&self, path: &str, pairs: &[NodePair]) -> Result<usize, StoreError> {
        let shadow = self.write_shadow()?;
        self.layer_transaction(|rows| {
            let below = self.base.nodes_by_file(path)?.into_iter().map(|node| node.id).collect();
            let layer = self.overlay.nodes_by_file(path)?.into_iter().map(|node| node.id).collect();
            put_node_pairs(rows, &*self.base, &below, &layer, pairs, &|id| shadow.hides_node(id))
        })
    }
}
