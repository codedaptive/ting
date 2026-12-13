//! Find working copies, list their revisions and choose a sibling index to copy.

pub mod git;
pub use git::*;
mod git_commit_distance;
mod git_commit_distance_distance;
mod git_worktree_root;
mod list_git_worktrees;
mod list_worktrees_of_common_dir;
mod pick_nearest_indexed_sibling;
pub use repo_api::CommitDistance;
pub use git_commit_distance::GitCommitDistance;
pub use repo_api::GitWorktreeEntry;
pub use git_worktree_root::git_worktree_root;
pub use list_git_worktrees::list_git_worktrees;
pub use list_worktrees_of_common_dir::list_worktrees_of_common_dir;
pub use pick_nearest_indexed_sibling::pick_nearest_indexed_sibling;
pub use repo_api::SiblingIndex;

/// Read worktrees with the caller's version control client.
pub struct GitWorktrees<'a>(pub &'a dyn Vcs);

impl repo_api::Worktrees for GitWorktrees<'_> {
    fn worktrees(&self, path: &std::path::Path) -> Option<Vec<GitWorktreeEntry>> {
        list_git_worktrees(self.0, path)
    }

    fn roots_of_store(&self, store: &std::path::Path) -> Option<Vec<std::path::PathBuf>> {
        list_worktrees_of_common_dir(self.0, store)
    }
}
