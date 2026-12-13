//! The nearest git entry at or above the real location of a call's path, without spawning git.

use super::{canonical_with_missing_tail, default_vcs};
use ccvcslib::{OwnRepository, Vcs};
use std::path::{Path, PathBuf};

/// The first ancestor of `project_path` that the program's `Vcs` (`default_vcs`) calls a repository of its own in
/// `own_repository`: a main checkout or submodule (`Embedded`) or a linked worktree (`OtherWorkingCopy`). That answer
/// comes from the file system alone, so no git process is spawned. A `.git` entry that is neither a folder nor a file
/// (a FIFO or a socket) does not mark a root.
/// Resolve the existing prefix first so a symlink with a missing tail follows its target's ancestors.
pub fn git_root_by_stat(project_path: &Path) -> Option<PathBuf> {
    let vcs = default_vcs();
    canonical_with_missing_tail(project_path)
        .ancestors()
        .find(|dir| {
            matches!(
                vcs.own_repository(dir),
                Ok(OwnRepository::Embedded | OwnRepository::OtherWorkingCopy)
            )
        })
        .map(Path::to_path_buf)
}
