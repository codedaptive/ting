use ::shared::UnresolvedReference;

use super::shadowed_reads::ShadowedReads;
use crate::database::keys::ReferenceKey;

impl ShadowedReads {
    pub(in crate::database) fn hides_base_reference(&self, reference: &UnresolvedReference) -> bool {
        self.hides_base_key(&ReferenceKey::from(reference), reference.file_path.as_deref())
    }
}
