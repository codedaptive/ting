use super::shadowed_reads::ShadowedReads;
use crate::database::keys::ReferenceKey;

impl ShadowedReads {
    pub(in crate::database) fn hides_base_key(&self, key: &ReferenceKey, file_path: Option<&str>) -> bool {
        self.hides_reference_key(key) || file_path.is_some_and(|path| self.hides_content(path))
    }
}
