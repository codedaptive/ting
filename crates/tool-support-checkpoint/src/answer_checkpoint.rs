//! `AnswerCheckpoint`: the workspace state an answer was built against (fork 4fdda779 checkpoint.ts:16-35).

use crate::Dirty;

/// The wait fields (`waited_ms`, `timed_out`, `sync_error`) are set only by a `fresh` wait; `read_checkpoint`
/// leaves them at `0`, `false` and `None`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnswerCheckpoint {
    /// The project root's revision; `None` outside git or when it cannot be read.
    pub head: Option<String>,
    /// The hash of the uncommitted changes under the project root; `Dirty::None` when there are none or git fails.
    pub dirty: Dirty,
    /// Source files the index has not caught up with (added + modified + removed); `None` when unmeasured.
    pub pending: Option<usize>,
    /// `pending == Some(0)`.
    pub fresh: bool,
    /// Time spent waiting for the index; 0 when no wait was asked for.
    pub waited_ms: u64,
    /// A fresh wait was asked for and its bound passed before the index caught up.
    pub timed_out: bool,
    /// Why the index could not be synced during a fresh wait.
    pub sync_error: Option<String>,
}
