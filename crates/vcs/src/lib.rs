//! Version control for Ting. Both sets of questions use the same Git client and error types.

pub use vcs_history::{ChangeKind, ChangedPath, Changes, ChangesSince, Revision};
pub use vcs_worktree::{
    CallControl, GitEnvPolicy, GitVcs, IgnoreRole, IgnoreRuleFile, OwnRepository, PathContent,
    SiblingWorkingCopy, UncommittedPath, Vcs, VcsError, VcsFailure, WorkingCopyFiles, WorktreeLink,
};
