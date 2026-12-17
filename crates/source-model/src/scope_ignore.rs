//! `ScopeIgnore`: the workspace-scope matcher, embedded repos and project settings included.

use std::collections::HashSet;

use crate::DefaultIgnore;
use shared_files::GitignoreRules;

/// The fork's `ScopeIgnore`, built by `build_scope_ignore`. Ordinary paths get the root's matcher plus the folders
/// git reports as ignored; paths inside an embedded repo get that repo's own matcher, since the parent's `.gitignore`
/// hides a child repo from git, not from the index. Shared by the git scan and anything that prunes folders (a
/// watcher), so they apply the same rules; the directory walk applies each folder's own `.gitignore`, which this
/// matcher does not read, and inside an embedded repo the root's rules rather than that repo's own (fork
/// index.ts:2005-2135), so on a walk root the scopes can differ.
pub struct ScopeIgnore {
    /// Built-in defaults, root `.gitignore`, `.git/info/exclude`, `core.excludesFile`.
    pub(crate) root_matcher: DefaultIgnore,
    /// Each embedded repo's root (root-relative, trailing slash) and matcher, longest root first so a path in a
    /// nested embedded repo hits the innermost one.
    pub(crate) embedded: Vec<(String, DefaultIgnore)>,
    /// The built-in defaults alone, which apply to every full path.
    pub(crate) defaults: DefaultIgnore,
    /// The project's `exclude` patterns, checked first against the full path.
    pub(crate) exclude: Option<GitignoreRules>,
    /// The project's `include` patterns, and the folders leading to them, which stay walkable.
    pub(crate) include: Option<GitignoreRules>,
    pub(crate) include_roots: Vec<String>,
    /// Folders `git ls-files --exclude-standard` reports as ignored (root-relative, trailing slash), matched as
    /// literal path prefixes, never as patterns: as a pattern `src/` would also hide every `src/` below the root, and
    /// a folder named `[draft]` would read as a glob. The same listing is the ignored paths `git_visible_files` counts.
    pub(crate) git_ignored_dirs: HashSet<String>,
}

impl ScopeIgnore {
    /// Combine the project and embedded matchers. The deepest matching repository wins.
    pub fn new(
        config: &shared_model::ScanConfig,
        root_matcher: DefaultIgnore,
        mut embedded: Vec<(String, DefaultIgnore)>,
        git_ignored_dirs: impl IntoIterator<Item = String>,
    ) -> Self {
        embedded.sort_by_key(|(rel, _)| std::cmp::Reverse(rel.len()));
        Self {
            root_matcher,
            embedded,
            defaults: crate::defaults_only_ignore(),
            exclude: crate::optional_rules(&config.exclude),
            include: crate::optional_rules(&config.include),
            include_roots: crate::include_static_roots(&config.include),
            git_ignored_dirs: git_ignored_dirs.into_iter().collect(),
        }
    }

    /// Return the literal paths from the repository listing for the skip tally.
    pub fn ignored_directories(&self) -> impl Iterator<Item = &str> {
        self.git_ignored_dirs.iter().map(String::as_str)
    }
}
