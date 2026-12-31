use persistence_kit::RowStore;

use super::graph_identity::graph_identity;
use super::{LeasedStore, RegistryStore};
use crate::StoreError;

pub(super) fn leased_store_of(rows: &dyn RowStore, store: &RegistryStore) -> Result<Option<LeasedStore>, StoreError> {
    Ok(match store {
        RegistryStore::Graph(id) => graph_identity(rows, *id)?.map(LeasedStore::Graph),
        RegistryStore::Generation { key, generation } => {
            Some(LeasedStore::Generation { key: key.clone(), generation: *generation })
        }
    })
}
