use ::shared::UnresolvedReference;

use super::shadowed_reads::ShadowedReads;

impl ShadowedReads {
    pub(in crate::database) fn hides_base_reference(&self, reference: &UnresolvedReference) -> bool {
        self.hides_reference(reference)
            || reference.file_path.as_deref().is_some_and(|path| self.hides_content(path))
    }
}
