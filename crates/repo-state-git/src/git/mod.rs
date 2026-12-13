//! Client types retained for callers that supply a Vcs, including deadline-bound Git clients.
//! Tests can also supply a closure-based client and a temporary checkout.

pub use ccvcslib::{
    CallControl, ChangeKind, ChangedPath, GitVcs, IgnoreRole, IgnoreRuleFile, OwnRepository, Revision,
    SiblingWorkingCopy, Vcs, VcsError, WorkingCopyFiles, WorktreeLink,
};
#[cfg(feature = "test-support")]
pub mod fake_vcs;
#[cfg(feature = "test-support")]
mod fake_vcs_default;
#[cfg(feature = "test-support")]
mod fake_vcs_vcs;
#[cfg(feature = "test-support")]
pub mod test_dir;
#[cfg(feature = "test-support")]
pub(crate) use test_dir::TestDir;
#[cfg(feature = "test-support")]
mod temp_dir;
#[cfg(feature = "test-support")]
pub use temp_dir::temp_dir;
#[cfg(feature = "test-support")]
mod test_dir_deref;
#[cfg(feature = "test-support")]
mod test_dir_as_ref;
#[cfg(feature = "test-support")]
mod test_dir_subdir;
