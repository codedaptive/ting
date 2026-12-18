//! The version-control seam of repo-state: `::vcs`'s `Vcs` and `GitVcs`, re-exported for the crates above, which
//! the worktree functions take, with the types its answers carry (among them `IgnoreRuleFile` and its `IgnoreRole`,
//! from `ignore_rule_files_by_role`) and `CallControl`, the deadline and cancel handle a `GitVcs::under` call runs
//! under; and, for tests, `FakeVcs` and the test-folder support (`TestDir`, `temp_dir`). The path helpers
//! (`canonical_path`, `nearest_existing_directory`) are `::shared::git`'s, used as they are.

pub use ::vcs::{
    CallControl, ChangeKind, ChangedPath, GitVcs, IgnoreRole, IgnoreRuleFile, OwnRepository, Revision,
    RevisionEntryKind, SiblingWorkingCopy, TrackedEntry, Vcs, VcsError, WorkTreeState, WorkingCopyFiles, WorktreeLink,
};
#[cfg(any(test, feature = "test-support"))]
pub mod fake_vcs;
#[cfg(any(test, feature = "test-support"))]
mod fake_vcs_default;
#[cfg(any(test, feature = "test-support"))]
mod fake_vcs_vcs;
#[cfg(any(test, feature = "test-support"))]
pub mod test_dir;
#[cfg(any(test, feature = "test-support"))]
pub(crate) use test_dir::TestDir;
#[cfg(any(test, feature = "test-support"))]
mod temp_dir;
#[cfg(any(test, feature = "test-support"))]
pub use temp_dir::temp_dir;
#[cfg(any(test, feature = "test-support"))]
mod test_dir_deref;
#[cfg(any(test, feature = "test-support"))]
mod test_dir_as_ref;
#[cfg(any(test, feature = "test-support"))]
mod test_dir_subdir;
#[cfg(test)]
mod test_dir_tests;
#[cfg(test)]
mod test_dir_as_ref_tests;
#[cfg(test)]
mod test_dir_deref_tests;
#[cfg(test)]
mod test_dir_subdir_tests;
