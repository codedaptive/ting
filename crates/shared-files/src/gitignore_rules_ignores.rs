//! `GitignoreRules::ignores`: one path against the rules, parent first.

use super::GitignoreRules;

impl GitignoreRules {
    /// Whether `rel` (relative, `/`-separated, a trailing `/` for a directory) is ignored: some folder above it is,
    /// or the last rule matching it is not a negation. A folder above it being ignored wins over any negation of
    /// the path itself, as in git and the npm `ignore` matcher (`a/` then `!a/b` keeps `a/b` ignored).
    pub fn ignores(&self, rel: &str) -> bool {
        self.ancestor_ignored(rel) || self.matcher.matched(rel.trim_end_matches('/'), rel.ends_with('/')).is_ignore()
    }
}
