//! Git queries about revisions, ancestry, changed paths and patches.

pub use ccvcslib::{
    ChangeKind, ChangedPath, Changes, ChangesSince, GitVcs, Revision, Vcs, VcsError,
};
