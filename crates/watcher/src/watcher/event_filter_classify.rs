use super::event_filter::EventFilter;
use super::is_always_ignored::is_always_ignored;
use super::is_scope_file::{CONFIG_FILE, GITIGNORE, GIT_INFO_EXCLUDE, NESTED_GITIGNORE_SUFFIX};
use super::path_verdict::PathVerdict;
use ::source_files::is_source_file;

impl EventFilter {
    pub(super) fn classify(&self, rel: &str) -> PathVerdict {
        if rel == GIT_INFO_EXCLUDE {
            return PathVerdict::ScopeFile;
        }
        if is_always_ignored(rel, &self.config.index_folder) {
            return PathVerdict::Ignored;
        }
        if rel == CONFIG_FILE || rel == GITIGNORE {
            return PathVerdict::ScopeFile;
        }
        if self.scope.ignores(rel) {
            return PathVerdict::Ignored;
        }
        if rel.ends_with(NESTED_GITIGNORE_SUFFIX) {
            return PathVerdict::ScopeFile;
        }
        if is_source_file(rel, Some(&self.config.overrides), Some(&self.root)) {
            PathVerdict::Source
        } else {
            PathVerdict::NonSource
        }
    }
}
