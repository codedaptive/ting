use super::shadow_delta::ShadowDelta;

impl ShadowDelta {
    pub(super) fn rebuild_in_place(&self) -> bool {
        self.nodes_changed || self.reload_references()
            || (self.in_place_removed.is_none() && self.tables.contains("unresolved_refs"))
    }
}
