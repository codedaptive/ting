use crate::merge::PROJECT_FLAG_SEEDED;
use crate::paths::is_absent;
use crate::records::RegisteredProject;
use repo_state_git::list_worktrees_of_common_dir;
use repo_state_worktrees::{locate_repository, worktree_in_listing, ListingVerdict};
use ccvcslib::{Vcs, WorktreeLink};
use shared_paths::canonical_path;
use std::path::{Path, PathBuf};

/// The fork's `judgeNow`. `Gone` without asking git when nothing is at the root (lstat NotFound or NotADirectory).
/// Otherwise the judged worktree's repository is located from its `.git` file or the record's common dir, and its
/// worktrees are listed through `vcs`; either failing is `Indeterminate`. Not listed is `Gone`, a listing that could
/// not be checked is `Indeterminate`, and listed is `Live`: with the located common dir, canonical as registration
/// records it, when the `.git` file led there and the record's common dir is unset or absent; else with none.
pub fn judge_root(vcs: &dyn Vcs, rec: &RegisteredProject) -> TeardownVerdict {
    if is_absent(Path::new(&rec.root)) {
        return TeardownVerdict::Gone;
    }
    let worktree = judged_worktree(vcs, rec);
    let Some(located) = locate_repository(vcs, &worktree, rec.common_dir.as_deref().map(Path::new)) else {
        return TeardownVerdict::Indeterminate;
    };
    let Some(listed) = list_worktrees_of_common_dir(vcs, &located.common_dir) else {
        return TeardownVerdict::Indeterminate;
    };
    match worktree_in_listing(&worktree, &listed) {
        ListingVerdict::NotListed => TeardownVerdict::Gone,
        ListingVerdict::Unchecked => TeardownVerdict::Indeterminate,
        ListingVerdict::Listed => {
            let record_lacks_common_dir = rec.common_dir.as_deref().is_none_or(|dir| is_absent(Path::new(dir)));
            let common_dir = (located.from_git_file && record_lacks_common_dir)
                .then(|| canonical_path(&located.common_dir).to_string_lossy().into_owned());
            TeardownVerdict::Live { common_dir }
        }
    }
}

/// The fork's `judgedWorktree`: the root itself when the record is SEEDED (a seed, the only registration that sets
/// SEEDED, makes its index at a git worktree's toplevel); otherwise the nearest folder at or above the root whose
/// `.git` is not absent, as `vcs.worktree_link` answers it, and the root when none has one. Only `Absent` counts as
/// no `.git`: a dangling link answers `Unknown`, and a `vcs` error is taken as present too.
pub(crate) fn judged_worktree(vcs: &dyn Vcs, rec: &RegisteredProject) -> PathBuf {
    let root = Path::new(&rec.root);
    if rec.flags & PROJECT_FLAG_SEEDED != 0 {
        return root.to_path_buf();
    }
    root.ancestors()
        .find(|dir| !matches!(vcs.worktree_link(dir), Ok(WorktreeLink::Absent)))
        .unwrap_or(root)
        .to_path_buf()
}

/// The fork's `Verdict`: a root is `Gone` only on positive evidence (its folder is absent, or its repository was
/// listed and holds no worktree that is the same directory); `Indeterminate` when that cannot be told, so the root
/// is kept and judged again by the next sweep.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TeardownVerdict {
    /// The root's folder is absent, or its repository lists no worktree that is its judged worktree.
    Gone,
    /// The repository lists the judged worktree. `common_dir`: the canonical common dir the record should take,
    /// set only when the worktree's own `.git` file led to it and the record's common dir is unset or not on disk.
    Live { common_dir: Option<String> },
    /// The repository could not be located, git could not list it, or the worktree or a listed one could not be checked.
    Indeterminate,
}
