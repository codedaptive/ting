//! `NameFilter::lets`.

use crate::name_filter::NameFilter;

impl NameFilter {
    /// Whether `name` gets through: shown (or no `show` list) and not hidden (fork `lets`, `dart-libraries.ts:55-57`).
    pub fn lets(&self, name: &str) -> bool {
        self.show.as_ref().is_none_or(|shown| shown.contains(name))
            && self.hide.as_ref().is_none_or(|hidden| !hidden.contains(name))
    }
}
