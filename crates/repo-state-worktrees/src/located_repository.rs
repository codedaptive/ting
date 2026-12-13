//! `LocatedRepository`: a worktree's repository, found from its `.git` file or the record, its common dir confirmed
//! by the version-control system.

use std::path::PathBuf;

/// The fork's `Located` (teardown.ts:185-189, fork 4fdda779): the repository `locate_repository` found for a
/// worktree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocatedRepository {
    /// The repository's git common dir, the dir that names itself as its git common dir.
    pub common_dir: PathBuf,
    /// True when the worktree's own `.git` file led here; false when it is the recorded common dir.
    pub from_git_file: bool,
}
