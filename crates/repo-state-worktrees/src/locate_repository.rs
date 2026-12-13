//! Verify the common store recorded for a checkout.
use crate::LocatedRepository;
use ccvcslib::{Vcs, WorktreeLink};
use std::path::Path;
use vcs_worktree::is_common_store;

/// A link takes precedence over the record. Only absent and directory markers allow fallback.
/// Reject unreadable markers, incomplete links and directories that do not identify their own store.
pub fn locate_repository(
    vcs: &dyn Vcs,
    worktree: &Path,
    recorded_common_dir: Option<&Path>,
) -> Option<LocatedRepository> {
    match vcs.worktree_link(worktree).ok()? {
        WorktreeLink::Linked { common, .. } => common
            .filter(|dir| is_common_store(vcs, dir))
            .map(|common_dir| LocatedRepository { common_dir, from_git_file: true }),
        WorktreeLink::Absent | WorktreeLink::Folder => recorded_common_dir
            .filter(|dir| is_common_store(vcs, dir))
            .map(|dir| LocatedRepository { common_dir: dir.to_path_buf(), from_git_file: false }),
        WorktreeLink::Unknown => None,
    }
}
