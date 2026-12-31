use super::shadow_delta::ShadowDelta;

impl ShadowDelta {
    pub(super) fn reload_edges(&self) -> bool {
        self.tables.contains("edge_overrides")
    }
}
