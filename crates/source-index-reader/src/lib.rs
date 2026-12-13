//! Read source changes through an open store.
use source_index_api::{IndexChanges, PendingChangeCounts};
use repo_state_freshness::{changes_since_index, count_changes_since_index, ChangesSinceIndexOptions};
use std::path::Path;

/// Read one index with the scan settings and deadline supplied by the program.
pub struct IndexReader<'a> {
    pub store: &'a store::Store,
    pub options: &'a ChangesSinceIndexOptions<'a>,
}

impl IndexChanges for IndexReader<'_> {
    type Error = store::StoreError;
    fn count(&self, root: &Path) -> Result<PendingChangeCounts, Self::Error> {
        count_changes_since_index(root, self.store, &self.options.scan)
    }

    fn measure(&self, root: &Path) -> Result<Option<PendingChangeCounts>, Self::Error> {
        changes_since_index(root, self.store, self.options)
    }
}
