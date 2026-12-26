use super::count_unheld_ignored::Count;
use super::include_reaches_below::include_reaches_below;

impl Count<'_> {
    pub(super) fn unreadable(&mut self, rel: &str) {
        if include_reaches_below(&self.config.include, rel) {
            self.stats.not_indexed_unnamed += 1;
        } else {
            self.stats.ignored_paths += 1;
            self.stats.ignored_data += 1;
        }
    }
}
