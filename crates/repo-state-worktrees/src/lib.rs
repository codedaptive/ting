//! Locate repositories and distinguish linked worktrees from nested repositories.

use repo_state_git::{git_worktree_root, Vcs, VcsError};
mod classify_nested_repository_vcs;
mod common_dir_answer;
mod detect_worktree_index_mismatch;
mod directory_identity;
mod git_common_dir;
mod identity_of;
mod locate_repository;
mod nested_repository_below;
mod path_identity;
mod same_directory;
mod worktree_in_listing;
mod worktree_mismatch_notice;
mod worktree_mismatch_warning;
pub use classify_nested_repository_vcs::classify_nested_repository_vcs;
pub use detect_worktree_index_mismatch::detect_worktree_index_mismatch;
pub use git_common_dir::git_common_dir;
pub use repo_api::ListingVerdict;
pub use locate_repository::locate_repository;
pub use repo_api::LocatedRepository;
pub use repo_api::NestedRepository;
pub use nested_repository_below::nested_repository_below;
pub use repo_api::NestedVerdict;
pub use worktree_in_listing::worktree_in_listing;
pub use repo_api::WorktreeIndexMismatch;
pub use worktree_mismatch_notice::worktree_mismatch_notice;
pub use worktree_mismatch_warning::worktree_mismatch_warning;

use std::path::{Path, PathBuf};

/// Check the index and checkout relationship with a caller-supplied client.
pub struct GitLayout<'a>(pub &'a dyn Vcs);

impl repo_api::RepositoryLayout for GitLayout<'_> {
    fn nested(&self, path: &Path, index: &Path) -> NestedVerdict {
        classify_nested_repository_vcs(self.0, path, index)
    }

    fn mismatch(&self, path: &Path, index: &Path) -> Option<WorktreeIndexMismatch> {
        detect_worktree_index_mismatch(self.0, path, index)
    }

    fn locate(&self, tree: &Path, recorded: Option<&Path>) -> Option<LocatedRepository> {
        locate_repository(self.0, tree, recorded)
    }

    fn membership(&self, tree: &Path, listed: &[PathBuf]) -> ListingVerdict {
        worktree_in_listing(tree, listed)
    }
}
