use ::shared::UnresolvedReference;

use super::sync_reads::SyncReads;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;

impl SyncReads for Store {
    fn metadata(&self, key: &str) -> Result<Option<String>, StoreError> {
        Store::metadata(self, key)
    }

    fn distinct_node_names(&self) -> Result<Vec<String>, StoreError> {
        Store::distinct_node_names(self)
    }

    fn pending_references_in_files_after(
        &self,
        files: &[String],
        after: i64,
        limit: usize,
        prerequisites: Option<bool>,
    ) -> Result<Vec<UnresolvedReference>, StoreError> {
        Store::pending_references_in_files_after(self, files, after, limit, prerequisites)
    }

    fn pending_references_in_files_count(&self, files: &[String]) -> Result<usize, StoreError> {
        Store::pending_references_in_files_count(self, files)
    }

    fn has_synthesized_edges_touching_file(&self, path: &str) -> Result<bool, StoreError> {
        Store::has_synthesized_edges_touching_file(self, path)
    }

    fn was_synthesis_input(&self, path: &str) -> Result<bool, StoreError> {
        Store::was_synthesis_input(self, path)
    }
}
