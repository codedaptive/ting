//! `locate_repository`: a worktree's git common dir, from what `Vcs::worktree_link` reads in its `.git` entry or
//! taken from the record.

use std::path::Path;

use ::shared_paths::canonical_path;

use super::LocatedRepository;
use crate::Vcs;
use repo_api::{RepositoryPaths, WorktreeLink};
use shared_git::GitPaths;

/// The fork's `locateRepository` with `dotGitKind` and `readPrefixedLine` (teardown.ts:223-294, fork 4fdda779).
/// `vcs.worktree_link` reads `<worktree>/.git`: when it is a `gitdir: ` file whose admin dir's `commondir` names a
/// common dir, that dir comes back with `from_git_file: true`. When `.git` is missing or a directory:
/// `recorded_common_dir` with `from_git_file: false`. Either dir is accepted only when the version-control system,
/// asked for the git common dir in it, names that dir itself (both canonical): a plain folder, or a folder inside
/// another repository's work tree, is not a repository. No file-system stat decides it; the dir comes back as given.
/// `None` when the `.git` entry cannot be told (`Unknown`: an lstat error other than absence, a link whose target
/// cannot be reached, neither file nor directory, an unreadable file or a first line that is not `gitdir: ` and a
/// target), when `commondir` is unreadable or its first line empty, when the dir is not its own common dir, when
/// `vcs` cannot answer, or when no recorded dir exists.
pub fn locate_repository(
    vcs: &dyn Vcs,
    worktree: &Path,
    recorded_common_dir: Option<&Path>,
) -> Option<LocatedRepository> {
    match GitPaths(vcs).worktree_link(worktree).ok()? {
        WorktreeLink::Linked { common, .. } => common
            .filter(|dir| is_own_common_dir(vcs, dir))
            .map(|common_dir| LocatedRepository { common_dir, from_git_file: true }),
        WorktreeLink::Absent | WorktreeLink::Folder => recorded_common_dir
            .filter(|dir| is_own_common_dir(vcs, dir))
            .map(|dir| LocatedRepository { common_dir: dir.to_path_buf(), from_git_file: false }),
        WorktreeLink::Unknown => None,
    }
}

fn is_own_common_dir(vcs: &dyn Vcs, dir: &Path) -> bool {
    super::git_common_dir(vcs, dir).is_some_and(|common| common == canonical_path(dir))
}
