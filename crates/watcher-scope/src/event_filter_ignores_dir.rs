//! `EventFilter::ignores_dir`: whether a folder is outside the watch scope.

use super::event_filter::EventFilter;
use super::is_always_ignored::is_always_ignored;

impl EventFilter {
    /// Always include the root. Skip Git and index data folders. Ask the scope about other
    /// directories with a trailing slash so rules like `build/` match.
    pub fn ignores_dir(&self, rel: &str) -> bool {
        if rel.is_empty() {
            return false;
        }
        is_always_ignored(rel, &self.config.index_folder) || self.scope.ignores(&format!("{rel}/"))
    }
}
