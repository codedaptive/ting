use std::path::{Path, PathBuf};

use repo_state::{Vcs, WorktreeLink};

use super::RegisteredProject;

pub(crate) fn judged_worktree(vcs: &dyn Vcs, rec: &RegisteredProject) -> PathBuf {
    let root = Path::new(&rec.root);
    root.ancestors()
        .find(|dir| !matches!(vcs.worktree_link(dir), Ok(WorktreeLink::Absent)))
        .unwrap_or(root)
        .to_path_buf()
}
