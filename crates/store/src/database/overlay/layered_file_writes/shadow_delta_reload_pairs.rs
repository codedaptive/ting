use super::shadow_delta::ShadowDelta;

impl ShadowDelta {
    pub(super) fn reload_pairs(&self) -> bool {
        self.nodes_changed || self.tables.contains("layer_node_pairs")
    }
}
