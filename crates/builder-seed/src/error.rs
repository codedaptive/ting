use std::fmt;
use std::path::PathBuf;
use store_kit::StoreError;

/// The ways `seed_from_sibling` fails (the fork's `seedFromSibling` throws, seed.ts:632-770). A failed seed leaves
/// the target as it found it, apart from files other processes put there meanwhile and a `.gitignore` it keeps while
/// another process holds the target's writer lock.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SeedError {
    /// The source worktree (this path) has no index file to copy.
    NoSourceIndex(PathBuf),
    /// The target worktree (this path) already has an index, or gained one while the seed ran.
    TargetTaken(PathBuf),
    /// Another process held the target worktree's (this path's) writer lock past the retries.
    TargetLocked(PathBuf),
    /// The source could not be fenced for a clean copy: its writer lock was held, or its WAL was not empty.
    SourceBusy(String),
    /// A file operation failed; the message says which.
    Io(String),
    /// The store failed to open or write a database; the store's message.
    Store(String),
}

impl fmt::Display for SeedError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SeedError::NoSourceIndex(root) => write!(f, "{} has no index to seed from", root.display()),
            SeedError::TargetTaken(root) => write!(f, "{} already has an index", root.display()),
            SeedError::TargetLocked(root) => {
                write!(f, "{}'s index is locked by another process", root.display())
            }
            SeedError::SourceBusy(reason) => write!(f, "seed source busy: {reason}"),
            SeedError::Io(reason) => write!(f, "seed I/O failed: {reason}"),
            SeedError::Store(reason) => write!(f, "seed store call failed: {reason}"),
        }
    }
}

impl std::error::Error for SeedError {}

impl From<std::io::Error> for SeedError {
    fn from(error: std::io::Error) -> Self {
        SeedError::Io(error.to_string())
    }
}

impl From<StoreError> for SeedError {
    fn from(error: StoreError) -> Self {
        SeedError::Store(error.to_string())
    }
}
