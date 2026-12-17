use crate::Store;
use graph_api::{FailedReferenceReads, IndexStatusReads};
use graph_data::{GraphError, IndexCompletion};
use shared_model::{Node, UnresolvedReference};

impl IndexStatusReads for Store {
    fn db_size_bytes(&self) -> u64 {
        std::fs::metadata(self.path()).map_or(0, |meta| meta.len())
    }

    fn wal_size_bytes(&self) -> u64 {
        self.db().wal_size_bytes()
    }

    fn completion(&self) -> Result<IndexCompletion, GraphError> {
        Ok(self.completion()?)
    }

    fn copied_in(&self) -> Result<bool, GraphError> {
        Ok(self.copied_in()?)
    }
}

impl FailedReferenceReads for Store {
    fn failed_references_with_full_name(&self, names: &[&str])
        -> Result<Vec<(UnresolvedReference, Node)>, GraphError>
    {
        Ok(self.failed_references_with_full_name(names)?)
    }
}
