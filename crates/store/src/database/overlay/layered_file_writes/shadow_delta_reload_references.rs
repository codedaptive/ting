use super::shadow_delta::ShadowDelta;

impl ShadowDelta {
    pub(super) fn reload_references(&self) -> bool {
        self.tables.contains("reference_overrides") && !matches!(self.in_place, Some((_, Some(_))))
    }
}
