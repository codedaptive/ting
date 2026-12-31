use ::shared::UnresolvedReference;
use crate::SyncReads;
use crate::database::base::store_error::StoreError;
use super::shared_reader::SharedReader;

impl SyncReads for SharedReader {
    fn metadata(&self, key: &str) -> Result<Option<String>, StoreError> {
        self.pick().metadata(key)
    }

    fn distinct_node_names(&self) -> Result<Vec<String>, StoreError> {
        self.pick().distinct_node_names()
    }

    fn pending_references_in_files_after(
        &self,
        files: &[String],
        after: i64,
        limit: usize,
        prerequisites: Option<bool>,
    ) -> Result<Vec<UnresolvedReference>, StoreError> {
        self.pick().pending_references_in_files_after(files, after, limit, prerequisites)
    }

    fn pending_references_in_files_count(&self, files: &[String]) -> Result<usize, StoreError> {
        self.pick().pending_references_in_files_count(files)
    }

    fn has_synthesized_edges_touching_file(&self, path: &str) -> Result<bool, StoreError> {
        self.pick().has_synthesized_edges_touching_file(path)
    }

    fn was_synthesis_input(&self, path: &str) -> Result<bool, StoreError> {
        self.pick().was_synthesis_input(path)
    }
}
