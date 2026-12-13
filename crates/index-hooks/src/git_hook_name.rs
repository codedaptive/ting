//! `GitHookName`: the git hooks the sync hook can be installed in.

/// The fork's `GitHookName`: the hooks after which files on disk have changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GitHookName {
    PostCommit,
    PostMerge,
    PostCheckout,
}

impl GitHookName {
    /// The hook's file name in the hooks folder.
    pub fn as_str(self) -> &'static str {
        match self {
            GitHookName::PostCommit => "post-commit",
            GitHookName::PostMerge => "post-merge",
            GitHookName::PostCheckout => "post-checkout",
        }
    }
}
