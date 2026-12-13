//! `CommonDirAnswer`: what `Vcs::shared_store` said for a folder.

use std::path::{Path, PathBuf};

use shared_paths::canonical_path;
use crate::{Vcs, VcsError};

/// The fork's `CommonDirAnswer`. `NotARepository` is the version-control system saying so (`NotAWorkingCopy`;
/// for git, exit 128 with "not a git repository"); `Failed` is every other failure, including git's other exit-128
/// cases (a fatal config error, a `safe.directory` refusal), which say nothing about whether the folder is a
/// repository.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum CommonDirAnswer {
    Dir(PathBuf),
    NotARepository,
    Failed,
}

impl CommonDirAnswer {
    /// Asks `Vcs::shared_store` in `dir`. The store comes back already joined onto `dir` (an absolute store as it
    /// is), so it is only made canonical here. Only NotAWorkingCopy means "not a repository".
    pub(super) fn of(vcs: &dyn Vcs, dir: &Path) -> CommonDirAnswer {
        match vcs.shared_store(dir) {
            Ok(store) => CommonDirAnswer::Dir(canonical_path(&store)),
            Err(VcsError::NotAWorkingCopy) => CommonDirAnswer::NotARepository,
            Err(_) => CommonDirAnswer::Failed,
        }
    }
}
