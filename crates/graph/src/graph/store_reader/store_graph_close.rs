use std::sync::Arc;

use ::store::StoreError;

use super::store_graph::StoreGraph;

impl StoreGraph {
    pub fn close(self) -> Result<(), StoreError> {
        let mut result = Ok(());
        for reader in self.readers {
            match Arc::try_unwrap(reader) {
                Ok(store) => result = result.and(store.close()),
                Err(shared) => drop(shared),
            }
        }
        result
    }
}
