use ::shared::UnresolvedReference;

use super::encode::encode;
use super::layered_store::LayeredStore;
use crate::database::base::StoreError;

impl LayeredStore {
    pub(super) fn layered_failed_references_in_files_unpaired(
        &self,
        files: &[String],
    ) -> Result<Vec<UnresolvedReference>, StoreError> {
        let shadow = self.shadowed_reads()?;
        let mut references = self.base.failed_references_in_files_unpaired(files)?;
        references.retain(|reference| {
            !shadow.hides_reference(reference)
                && !reference.file_path.as_deref().is_some_and(|path| shadow.hides_content(path))
        });
        for mut reference in self.overlay.failed_references_in_files(files)? {
            reference.row_id = reference.row_id.map(|id| {
                shadow.in_place.get(&id).copied().unwrap_or_else(|| encode(self.depth, id))
            });
            references.push(reference);
        }
        Ok(references)
    }
}
