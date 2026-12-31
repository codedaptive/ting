use super::shadowed_reads::ShadowedReads;

impl ShadowedReads {
    pub(in crate::database) fn in_place_local(&self, base_id: i64) -> Option<i64> {
        self.in_place_by_base.get(&base_id).copied()
    }
}
