use ::shared::UnresolvedReference;

use super::layered_store::LayeredStore;
use crate::database::base::store_error::StoreError;

impl LayeredStore {
    pub(super) fn layered_pending_references_in_files_after(
        &self,
        files: &[String],
        after: i64,
        limit: usize,
        prerequisites: Option<bool>,
    ) -> Result<Vec<UnresolvedReference>, StoreError> {
        self.require_current_pin()?;
        if files.is_empty() {
            return Ok(Vec::new());
        }
        let shadow = self.shadowed_reads()?;
        self.layered_pending(
            &shadow,
            |after, upper, limit| {
                self.pending_in_place(&shadow, after, upper, limit, prerequisites, |reference| {
                    reference.file_path.as_ref().is_some_and(|path| files.contains(path))
                })
            },
            after,
            limit,
            |after, limit| self.base.pending_references_in_files_after(files, after, limit, prerequisites),
            |after, limit| self.overlay.pending_references_in_files_after(files, after, limit, prerequisites),
        )
    }
}
