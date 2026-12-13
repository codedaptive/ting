//! `GitignoreRules::unignores`: whether the rules re-include a path.

use super::GitignoreRules;

impl GitignoreRules {
    /// The fork's `rules.test(rel).unignored`: no folder above `rel` is ignored and the last rule matching `rel`
    /// itself is a negation.
    pub fn unignores(&self, rel: &str) -> bool {
        !self.ancestor_ignored(rel)
            && self.matcher.matched(rel.trim_end_matches('/'), rel.ends_with('/')).is_whitelist()
    }
}
