use std::path::Path;

use super::include_reaches_below::include_reaches_below;
use super::include_walk::IncludeWalk;
use crate::discover::relative_path;

impl IncludeWalk<'_> {
    pub(super) fn count_unreadable(&mut self, dir: &Path) {
        let (Some(stats), Some(rel)) = (self.stats.as_deref_mut(), relative_path(self.root, dir)) else {
            return;
        };
        let rel = format!("{rel}/");
        if self.scope.ignores_folder(&rel, &(rel.clone(), usize::MAX))
            && include_reaches_below(&self.config.include, &rel)
            && self.held.insert(rel)
        {
            stats.not_indexed_unnamed += 1;
        }
    }
}
