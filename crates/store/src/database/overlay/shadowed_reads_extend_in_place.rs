use super::shadowed_reads::ShadowedReads;

impl ShadowedReads {
    pub(in crate::database) fn extend_in_place(&mut self, pairs: impl IntoIterator<Item = (i64, i64)>) {
        for (local, base) in pairs {
            if let Some(previous) = self.in_place.insert(local, base) {
                self.in_place_by_base.remove(&previous);
            }
            if let Some(previous) = self.in_place_by_base.insert(base, local) {
                self.in_place.remove(&previous);
            }
        }
    }
}
