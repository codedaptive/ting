//! `Segments::lookup`.

use crate::cached_regex_segments::Segments;
use regex::Regex;
use std::sync::Arc;

impl Segments {
    /// The cached `pattern`: protected first, then probation, whose hit moves the pattern to
    /// protected; the protected pattern that move pushes out goes back to probation.
    pub(crate) fn lookup(&mut self, pattern: &str) -> Option<Arc<Regex>> {
        if let Some(regex) = self.protected.get(pattern) {
            return Some(regex);
        }
        let regex = self.probation.get(pattern)?;
        self.probation.remove(pattern);
        if let Some((demoted, demoted_regex)) =
            self.protected.insert_evicting(pattern, Arc::clone(&regex))
        {
            self.probation.insert(&demoted, demoted_regex);
        }
        Some(regex)
    }
}
