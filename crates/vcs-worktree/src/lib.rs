//! Git queries about working copies, their files and ignore rules.

pub use ccvcslib::{
    CallControl, GitEnvPolicy, GitVcs, IgnoreRole, IgnoreRuleFile, OwnRepository, PathContent,
    Revision, SiblingWorkingCopy, UncommittedPath, Vcs, VcsError, VcsFailure, WorkingCopyFiles, WorktreeLink,
};

mod tree;
pub use tree::GitWorkingTree;
