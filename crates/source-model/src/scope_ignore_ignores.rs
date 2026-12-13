//! `ScopeIgnore::ignores`: one root-relative path against the workspace scope.

use crate::ScopeIgnore;

impl ScopeIgnore {
    /// Whether `rel` (root-relative, `/`-separated, a trailing `/` for a folder) is out of scope, in the fork's order:
    /// `exclude` drops it (tracked or not, anywhere); an `include` match keeps it unless a built-in default covers it
    /// (a folder on the way to an included subtree stays walkable); inside an embedded repo the defaults and that
    /// repo's rules decide, and its root itself is kept; a folder leading to an embedded repo is kept; otherwise the
    /// root's matcher and the folders git reports as ignored decide.
    pub fn ignores(&self, rel: &str) -> bool {
        if self.exclude.as_ref().is_some_and(|rules| rules.ignores(rel)) {
            return true;
        }
        if let Some(include) = &self.include {
            if !self.defaults.ignores(rel) {
                if rel.ends_with('/') {
                    if self
                        .include_roots
                        .iter()
                        .any(|root| root.starts_with(rel) || rel.starts_with(root.as_str()))
                    {
                        return false;
                    }
                } else if include.ignores(rel) {
                    return false;
                }
            }
        }
        for (root, matcher) in &self.embedded {
            if let Some(inner) = rel.strip_prefix(root.as_str()) {
                return !inner.is_empty() && (self.defaults.ignores(rel) || matcher.ignores(inner));
            }
        }
        if rel.ends_with('/') && self.embedded.iter().any(|(root, _)| root.starts_with(rel)) {
            return false;
        }
        self.root_matcher.ignores(rel) || self.in_git_ignored_dir(rel)
    }

    /// Whether `rel` is one of the folders git reported as ignored, or lies inside one.
    fn in_git_ignored_dir(&self, rel: &str) -> bool {
        !self.git_ignored_dirs.is_empty()
            && rel
                .match_indices('/')
                .any(|(at, _)| self.git_ignored_dirs.contains(&rel[..=at]))
    }
}
