//! `ScopeIgnore::ignores`: one root-relative path against the workspace scope.

use crate::discover::ScopeIgnore;

impl ScopeIgnore {
    pub fn ignores(&self, rel: &str) -> bool {
        if self.exclude.as_ref().is_some_and(|rules| rules.ignores(rel)) {
            return true;
        }
        if let Some(include) = &self.include {
            if !self.defaults.ignores(rel) {
                if rel.ends_with('/') {
                    if self.include_roots.iter().any(|root| root.starts_with(rel) || rel.starts_with(root.as_str())) {
                        return false;
                    }
                } else if include.ignores(rel) {
                    return false;
                }
            }
        }
        self.ignores_before_include(rel)
    }

    pub(in crate::discover) fn ignores_before_include(&self, rel: &str) -> bool {
        if self.exclude.as_ref().is_some_and(|rules| rules.ignores(rel)) {
            return true;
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
            && rel.match_indices('/').any(|(at, _)| self.git_ignored_dirs.contains(&rel[..=at]))
    }
}

#[cfg(test)]
#[path = "scope_ignore_ignores_before_include_tests.rs"]
mod scope_ignore_ignores_before_include_tests;
