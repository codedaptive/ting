use super::shadowed_reads::ShadowedReads;

impl ShadowedReads {
    pub(in crate::database) fn remove_in_place(&mut self, locals: &[i64]) {
        for local in locals {
            if let Some(base) = self.in_place.remove(local) {
                self.in_place_by_base.remove(&base);
            }
        }
    }
}
