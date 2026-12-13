//! Questions about a repository, answered without exposing a Git client or an index reader.

mod commit_distance;
mod git_worktree_entry;
mod history;
mod layout;
mod listing_verdict;
mod located_repository;
mod nested_repository;
mod nested_verdict;
mod pending_change_counts;
mod sibling_index;
mod working_tree;
mod worktree_index_mismatch;

pub use commit_distance::CommitDistance;
pub use git_worktree_entry::GitWorktreeEntry;
pub use history::*;
pub use layout::*;
pub use listing_verdict::ListingVerdict;
pub use located_repository::LocatedRepository;
pub use nested_repository::NestedRepository;
pub use nested_verdict::NestedVerdict;
pub use pending_change_counts::PendingChangeCounts;
pub use sibling_index::SiblingIndex;
pub use working_tree::*;
pub use worktree_index_mismatch::WorktreeIndexMismatch;

/// A missing checkout differs from a failed read of an existing repository.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RepoError {
    NotAWorkingCopy,
    Unavailable,
    Failed(String),
    Stopped,
}

pub type Answer<T> = Result<T, RepoError>;
