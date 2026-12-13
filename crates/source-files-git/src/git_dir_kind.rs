//! `GitDirKind`: what a directory's `.git` entry says about it.

/// The answer of `classify_git_dir`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum GitDirKind {
    /// A `.git` directory, or a pointer to a submodule checkout: distinct code to index as its own repo.
    Embedded,
    /// A pointer into a repo's `worktrees/`: a second working view of a repo already indexed; indexing it would
    /// duplicate the whole graph.
    Worktree,
    /// No `.git` entry.
    None,
}
