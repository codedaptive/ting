//! Locate repositories and distinguish linked worktrees from nested repositories.

mod classify_nested_repository_vcs;
mod detect_worktree_index_mismatch;
mod directory_identity;
mod identity_of;
mod listing_verdict;
mod locate_repository;
mod located_repository;
mod nested_repository;
mod nested_repository_below;
mod nested_verdict;
mod path_identity;
mod same_directory;
mod worktree_in_listing;
mod worktree_index_mismatch;
mod worktree_mismatch_notice;
mod worktree_mismatch_warning;

pub use classify_nested_repository_vcs::classify_nested_repository_vcs;
pub use detect_worktree_index_mismatch::detect_worktree_index_mismatch;
pub use listing_verdict::ListingVerdict;
pub use locate_repository::locate_repository;
pub use located_repository::LocatedRepository;
pub use nested_repository::NestedRepository;
pub use nested_repository_below::nested_repository_below;
pub use nested_verdict::NestedVerdict;
pub use worktree_in_listing::worktree_in_listing;
pub use worktree_index_mismatch::WorktreeIndexMismatch;
pub use worktree_mismatch_notice::worktree_mismatch_notice;
pub use worktree_mismatch_warning::worktree_mismatch_warning;
