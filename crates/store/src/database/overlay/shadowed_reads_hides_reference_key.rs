use super::shadowed_reads::ShadowedReads;
use crate::database::keys::ReferenceKey;

impl ShadowedReads {
    pub(in crate::database) fn hides_reference_key(&self, key: &ReferenceKey) -> bool {
        self.hides_node(&key.from_node_id) || self.reference_overrides.contains(key)
    }
}
