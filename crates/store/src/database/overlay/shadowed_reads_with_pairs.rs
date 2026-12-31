use super::shadowed_reads::ShadowedReads;
use crate::NodePair;

impl ShadowedReads {
    pub(super) fn with_pairs(mut self, pairs: Vec<NodePair>) -> Self {
        self.layer_by_base.clear();
        self.base_by_layer.clear();
        for NodePair { layer_node_id, base_node_id } in pairs {
            if self.node_ids.contains(&base_node_id) {
                self.layer_by_base.insert(base_node_id.clone(), layer_node_id.clone());
                self.base_by_layer.insert(layer_node_id, base_node_id);
            }
        }
        self
    }
}
