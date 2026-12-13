//! `read_git_exclude_extra_patterns`: git's root-relative excludes that are not the root `.gitignore`.

use std::path::Path;

use crate::read_gitignore_patterns::read_gitignore_patterns;
use crate::read_rule_file_patterns::read_rule_file_patterns;
use ccvcslib::Vcs;

/// The fork's `readGitExcludeExtraPatterns`: the lines of the files `vcs` gives (`Vcs::ignore_rule_files`), in its
/// order. From ccvcslib's `GitVcs` that is `<git dir>/info/exclude` when `root` has its own `.git` entry (the
/// per-worktree file for a linked worktree), then the file `core.excludesFile` names, a leading `~` expanded by
/// `GitVcs` from `HOME`. A file that doesn't exist is skipped. Same semantics as the root `.gitignore`, so they join
/// it in `build_default_ignore_with`.
pub(crate) fn read_git_exclude_extra_patterns(vcs: &dyn Vcs, root: &Path) -> Vec<String> {
    read_rule_file_patterns(vcs.ignore_rule_files(root).unwrap_or_default(), |path| {
        path.exists().then(|| read_gitignore_patterns(path))
    })
}
