//! `classify_git_dir`: what a directory's `.git` entry makes it, for embedded-repo discovery.

use std::path::Path;

use crate::git_dir_kind::GitDirKind;
use ccvcslib::{OwnRepository, Vcs, VcsError};

/// The fork's `classifyGitDir` (fork index.ts:903-924), answered by `vcs`'s `Vcs::own_repository`: no repository
/// entry is `None`, a repository of its own (a clone or a submodule checkout) is `Embedded`, and another working copy
/// of a repository stored elsewhere is `Worktree`.
pub(crate) fn classify_git_dir(vcs: &dyn Vcs, dir: &Path) -> GitDirKind {
    git_dir_kind_of(vcs.own_repository(dir))
}

/// The `GitDirKind` for a `Vcs::own_repository` answer. An Err is `None`: `GitVcs` answers from the file system and
/// does not err (it answers an unreadable pointer itself, as the fork does), so an Err comes only from a system that
/// cannot read the folder's own entry, the trait's default `Unavailable`. That is the fork's failed stat of `.git`
/// (fork :905-909), which answers 'none', so the folder is walked as ordinary files.
pub(super) fn git_dir_kind_of(answer: Result<OwnRepository, VcsError>) -> GitDirKind {
    match answer {
        Ok(OwnRepository::Embedded) => GitDirKind::Embedded,
        Ok(OwnRepository::OtherWorkingCopy) => GitDirKind::Worktree,
        Ok(OwnRepository::None) | Err(_) => GitDirKind::None,
    }
}
