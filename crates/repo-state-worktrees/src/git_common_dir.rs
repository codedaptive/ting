//! `git_common_dir`: the `.git` every worktree of one repository shares.

use std::path::{Path, PathBuf};

use super::common_dir_answer::CommonDirAnswer;
use crate::Vcs;

/// The fork's `gitCommonDir`: the canonical git common dir of `dir`'s repository. Linked worktrees of one repository
/// report the same one; a submodule or an embedded clone is a different repository and reports its own. `None`
/// when `dir` is not in a repository or the version-control system could not answer.
pub fn git_common_dir(vcs: &dyn Vcs, dir: &Path) -> Option<PathBuf> {
    match CommonDirAnswer::of(vcs, dir) {
        CommonDirAnswer::Dir(common) => Some(common),
        CommonDirAnswer::NotARepository | CommonDirAnswer::Failed => None,
    }
}
