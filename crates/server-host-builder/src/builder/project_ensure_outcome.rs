//! The server's view of the index builder's answer to `ensure`.

use super::UnbuiltDirectory;
use std::path::PathBuf;

/// A held index, an index being built, or no index with optional lifecycle guidance.
/// The server owns this shape independently of the builder's wire protocol.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProjectEnsureOutcome {
    Ready { root: PathBuf },
    Building { root: PathBuf },
    None {
        worktree: Option<PathBuf>,
        unbuilt: Option<UnbuiltDirectory>,
    },
}
