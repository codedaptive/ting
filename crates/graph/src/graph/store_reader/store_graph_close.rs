use ::store::StoreError;

use super::store_graph::StoreGraph;

impl StoreGraph {
    pub fn close(self) -> Result<(), StoreError> {
        let mut result = Ok(());
        for reader in self.readers {
            result = result.and(reader.close());
        }
        result
    }
}
