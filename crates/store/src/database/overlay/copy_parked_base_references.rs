use std::collections::BTreeSet;
use std::sync::atomic::AtomicBool;

use ::shared::UnresolvedReference;

use super::layered_store::LayeredStore;
use super::parked_base_references::parked_base_references;
use crate::database::base::store_error::StoreError;
use crate::database::keys::ReferenceKey;
use crate::layer_file::OverrideCause;

impl LayeredStore {
    pub(in crate::database) fn copy_parked_base_references(
        &self,
        wanted: impl Fn(&UnresolvedReference) -> bool,
        causes: impl Fn(&ReferenceKey) -> BTreeSet<OverrideCause>,
        stop: Option<&AtomicBool>,
    ) -> Result<bool, StoreError> {
        self.copy_listed_parked_base_references(
            |shadow| {
                Ok(parked_base_references(&*self.base, shadow)?
                    .into_iter()
                    .filter(|r| wanted(r))
                    .collect())
            },
            causes,
            stop,
        )
    }
}
