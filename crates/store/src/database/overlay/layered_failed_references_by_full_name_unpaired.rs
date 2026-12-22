use ::shared::UnresolvedReference;

use super::encode::encode;
use super::layered_store::LayeredStore;
use crate::database::base::store_error::StoreError;

impl LayeredStore {
    pub(super) fn layered_failed_references_by_full_name_unpaired(
        &self,
        names: &[&str],
    ) -> Result<Vec<UnresolvedReference>, StoreError> {
        let shadow = self.shadowed_reads()?;
        let mut references: Vec<UnresolvedReference> = self
            .base
            .failed_references_by_full_name_unpaired(names)?
            .into_iter()
            .filter(|reference| !shadow.hides_base_reference(reference))
            .collect();
        references.extend(self.overlay.failed_references_by_full_name(names)?.into_iter().map(|mut reference| {
            reference.row_id = reference
                .row_id
                .map(|id| shadow.in_place.get(&id).copied().unwrap_or_else(|| encode(self.depth, id)));
            reference
        }));
        Ok(references)
    }
}
