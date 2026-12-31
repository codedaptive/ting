use ::shared::UnresolvedReference;

use super::layered_store::LayeredStore;
use crate::database::base::store_error::StoreError;
use crate::database::layered::SyncReads;

impl SyncReads for LayeredStore {
    fn metadata(&self, key: &str) -> Result<Option<String>, StoreError> {
        self.require_current_pin()?;
        match self.overlay.metadata(key)? {
            Some(value) => Ok(Some(value)),
            None => self.base.metadata(key),
        }
    }

    fn distinct_node_names(&self) -> Result<Vec<String>, StoreError> {
        self.layered_distinct_node_names()
    }

    fn pending_references_in_files_after(
        &self,
        files: &[String],
        after: i64,
        limit: usize,
        prerequisites: Option<bool>,
    ) -> Result<Vec<UnresolvedReference>, StoreError> {
        self.layered_pending_references_in_files_after(files, after, limit, prerequisites)
    }

    fn pending_references_in_files_count(&self, files: &[String]) -> Result<usize, StoreError> {
        self.layered_pending_references_in_files_count(files)
    }

    fn has_synthesized_edges_touching_file(&self, path: &str) -> Result<bool, StoreError> {
        let shadow = self.shadowed_reads()?;
        Ok(self.overlay.has_synthesized_edges_touching_file(path)?
            || (!shadow.hides_content(path) && self.base.has_synthesized_edges_touching_file(path)?))
    }

    fn was_synthesis_input(&self, path: &str) -> Result<bool, StoreError> {
        let shadow = self.shadowed_reads()?;
        Ok(self.overlay.was_synthesis_input(path)? || (!shadow.hides_content(path) && self.base.was_synthesis_input(path)?))
    }
}
