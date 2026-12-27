use super::leased::leased;
use super::leased_store_of::leased_store_of;
use super::{Registry, RegistryStore, RetireOutcome};
use crate::StoreError;

impl Registry {
    pub fn discard_store(&self, store: &RegistryStore) -> Result<RetireOutcome, StoreError> {
        self.retire_checked(store, |rows| {
            let Some(leased_store) = leased_store_of(rows, store)? else { return Ok(None) };
            Ok(leased(rows, &leased_store)?.then_some(RetireOutcome::Leased))
        })
    }
}
