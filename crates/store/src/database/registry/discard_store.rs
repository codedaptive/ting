use super::graph_holder::graph_holder;
use super::leased::leased;
use super::leased_store_of::leased_store_of;
use super::{Registry, RegistryStore, RetireOutcome};
use crate::StoreError;

impl Registry {
    pub fn discard_store(&self, store: &RegistryStore) -> Result<RetireOutcome, StoreError> {
        self.retire_checked(store, |rows| {
            if let Some(target) = leased_store_of(rows, store)? {
                if leased(rows, &target)? {
                    return Ok(Some(RetireOutcome::Leased));
                }
            }
            match store {
                RegistryStore::Graph(id) if graph_holder(rows, *id, None)?.is_some() => {
                    Ok(Some(RetireOutcome::NeededByJob))
                }
                _ => Ok(None),
            }
        })
    }
}
