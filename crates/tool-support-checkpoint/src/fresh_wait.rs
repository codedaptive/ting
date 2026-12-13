//! `FreshWait`: what a bounded fresh wait ended with (fork 4fdda779 checkpoint.ts:320-376).

/// The outcome of `wait_for_fresh`, before head and dirty are read into an `AnswerCheckpoint`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FreshWait {
    /// Source files the index has not caught up with at the end; `None` when unmeasured.
    pub pending: Option<usize>,
    /// Time from the start of the wait to its end, by the wait's clock.
    pub waited_ms: u64,
    /// The bound passed before the index caught up.
    pub timed_out: bool,
    /// Why the index could not be synced.
    pub sync_error: Option<String>,
}
