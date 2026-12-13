//! Find the working copy and repository that own a path.

pub use ccvcslib::Vcs;
pub use shared_paths::{canonical_path, resolve_path};
pub mod canonical_with_missing_tail;
pub mod default_vcs;
pub mod git_common_dir;
pub mod git_root_by_stat;
pub mod is_same_or_below;
pub mod nearest_existing_directory;
pub mod working_copy_root;
pub use canonical_with_missing_tail::canonical_with_missing_tail;
pub use default_vcs::default_vcs;
pub use git_common_dir::git_common_dir;
pub use git_root_by_stat::git_root_by_stat;
pub use is_same_or_below::is_same_or_below;
pub use nearest_existing_directory::nearest_existing_directory;
pub use working_copy_root::working_copy_root;

mod paths;
pub use paths::GitPaths;

/// Preserve the difference between a missing checkout and a failed or interrupted read.
pub fn repo_error(error: ccvcslib::VcsError) -> repo_api::RepoError {
    use ccvcslib::VcsError;
    use repo_api::RepoError;
    match error {
        VcsError::NotAWorkingCopy => RepoError::NotAWorkingCopy,
        VcsError::Unavailable => RepoError::Unavailable,
        VcsError::Failed(reason) => RepoError::Failed(reason.to_string()),
        VcsError::Stopped { .. } => RepoError::Stopped,
    }
}
