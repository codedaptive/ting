pub use ::vcs::{
    folders_at_revision, CallControl, ChangeKind, ChangedPath, GitVcs, IgnoreRole, IgnoreRuleFile, Layer, Lineage,
    OwnRepository, Revision, RevisionEntry, RevisionEntryKind, SiblingWorkingCopy, TrackedEntry, Vcs, VcsError,
    WorkTreeState, WorkingCopyFiles, WorktreeLink,
};
#[cfg(any(test, feature = "test-support"))]
pub use ::vcs::{ConfigScope, ConfigSetting};
mod sparse_checkout_on;
pub use sparse_checkout_on::sparse_checkout_on;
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
mod fake_vcs_vcs_tests;
#[cfg(test)]
mod sparse_checkout_on_tests;
#[cfg(test)]
mod test_dir_tests;
#[cfg(test)]
mod test_dir_as_ref_tests;
#[cfg(test)]
mod test_dir_deref_tests;
#[cfg(test)]
mod test_dir_subdir_tests;
