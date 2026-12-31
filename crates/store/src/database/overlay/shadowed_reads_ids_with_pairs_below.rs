use super::shadowed_reads::ShadowedReads;

impl ShadowedReads {
    pub(super) fn ids_with_pairs_below(&self, ids: &[&str]) -> Vec<String> {
        let mut below: Vec<_> = ids.iter().map(|id| (*id).to_owned()).collect();
        below.extend(ids.iter().filter_map(|id| self.base_by_layer.get(*id)).cloned());
        below
    }
}
