//! Find working copies, list their revisions and choose a sibling index to copy.

pub mod git;
pub use git::*;
mod commit_distance;
mod git_commit_distance;
mod git_commit_distance_distance;
mod git_worktree_entry;
mod git_worktree_root;
mod list_git_worktrees;
mod list_worktrees_of_common_dir;
mod pick_nearest_indexed_sibling;
mod sibling_index;
pub use commit_distance::CommitDistance;
pub use git_commit_distance::GitCommitDistance;
pub use git_worktree_entry::GitWorktreeEntry;
pub use git_worktree_root::git_worktree_root;
pub use list_git_worktrees::list_git_worktrees;
pub use list_worktrees_of_common_dir::list_worktrees_of_common_dir;
pub use pick_nearest_indexed_sibling::pick_nearest_indexed_sibling;
pub use sibling_index::SiblingIndex;
