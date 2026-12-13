//! The git common dir of the repository a directory is in: what makes two worktrees one repository.

use super::{default_vcs, GitPaths};
use repo_api::RepositoryPaths;
use std::path::{Path, PathBuf};

/// The canonical git common dir of `dir`'s repository: the `.git` every worktree of one repository shares (a
/// nested repository or submodule has its own). It asks the program's `Vcs` (`default_vcs`) for its `shared_store` in
/// `dir`'s nearest existing directory; that `Vcs` owns the bounded wait and the environment, and resolves a relative
/// answer against that directory. None outside a repository, or when the `Vcs` fails.
pub fn git_common_dir(dir: &Path) -> Option<PathBuf> {
    GitPaths(&default_vcs()).common_dir(dir)
}
