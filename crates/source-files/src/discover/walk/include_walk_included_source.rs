use super::include_walk::IncludeWalk;
use super::is_unnamed_source_with::is_unnamed_source_with;
use super::unnamed_match::UnnamedMatch;
use crate::is_source_file_with;

impl IncludeWalk<'_> {
    pub(super) fn included_source(&self, rel: &str, unnamed: Option<&UnnamedMatch>) -> bool {
        if !self.include.ignores(rel) {
            return false;
        }
        let overrides = Some(&self.config.overrides);
        match unnamed {
            Some(item) => item.classification.as_deref().is_some_and(|path| {
                is_unnamed_source_with(self.files, path, item.raw.as_deref(), overrides, Some(self.root))
            }),
            None => is_source_file_with(self.files, rel, overrides, Some(self.root)),
        }
    }
}
