//! `judge_root`: whether a registered root is gone, live or cannot be told (fork 4fdda779 teardown.ts
//! `prepareJudgement`, `verdictFromListing` and `judgeNow`).
//! Proved by the zit_ tests in crates/ccting/tests/sync/builder_teardown.rs.

use std::path::Path;

use repo_state::{list_worktrees_of_common_dir, locate_repository, worktree_in_listing, ListingVerdict, Vcs};
use shared::git::canonical_path;

use super::is_absent::is_absent;
use super::judged_worktree::judged_worktree;
use super::{RegisteredProject, TeardownVerdict};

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
