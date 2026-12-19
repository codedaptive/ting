use std::collections::HashSet;

use ::shared::UnresolvedReference;

use super::copy_base_references::copy_base_references;
use super::layered_store::LayeredStore;
use super::parked_base_references::parked_base_references;
use super::visible_base_references::visible_base_references;
use crate::database::base::store_error::StoreError;
use crate::database::keys::ReferenceKey;

impl LayeredStore {
    pub(in crate::database) fn copy_parked_base_references(
        &self,
        wanted: impl Fn(&UnresolvedReference) -> bool,
    ) -> Result<(), StoreError> {
        let shadow = self.write_shadow()?;
        let parked: Vec<UnresolvedReference> =
            parked_base_references(&*self.base, &shadow)?.into_iter().filter(|reference| wanted(reference)).collect();
        let parked_ids: HashSet<i64> = parked.iter().filter_map(|reference| reference.row_id).collect();
        let keys: HashSet<ReferenceKey> = parked.iter().map(ReferenceKey::from).collect();
        let mut copies = Vec::new();
        for key in &keys {
            copies.extend(visible_base_references(&*self.base, &shadow, key)?);
        }
        if copies.is_empty() {
            return Ok(());
        }
        copies.sort_by_key(|reference| reference.row_id);
        drop(shadow);
        self.write_patching_shadow(Default::default(), Default::default(), |rows, _| {
            copy_base_references(rows, &copies, |reference| reference.row_id.is_some_and(|id| parked_ids.contains(&id)))
        })?;
        Ok(())
    }
}
