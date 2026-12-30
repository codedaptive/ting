use super::parallel_run::ParallelRun;
use ::shared::UnresolvedReference;
use ::store::StoreError;

impl ParallelRun<'_, '_> {
    pub(super) fn pending_after(
        &self,
        after: i64,
        limit: usize,
        prerequisites: Option<bool>,
    ) -> Result<Vec<UnresolvedReference>, StoreError> {
        match self.files {
            Some(files) => {
                self.store
                    .pending_references_in_files_after(files, after, limit, prerequisites)
            }
            None => self
                .store
                .own_pending_references_after(after, limit, prerequisites),
        }
    }
}
