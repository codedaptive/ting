use crate::is_source_file_with;
use super::unnamed_match::UnnamedMatch;
use super::include_walk::IncludeWalk;

impl IncludeWalk<'_> {
    pub(super) fn included_source(&self, rel: &str, unnamed: Option<&UnnamedMatch>) -> bool {
        let Some(classification) = unnamed.map_or(Some(rel), |item| item.classification.as_deref()) else {
            return false;
        };
        self.include.ignores(rel)
            && is_source_file_with(self.files, classification, Some(&self.config.overrides), Some(self.root))
    }
}
