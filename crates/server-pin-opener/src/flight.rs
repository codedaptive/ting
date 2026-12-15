//! The pinned opener's pass in flight (fork 4fdda779 pinned-open.ts:80-82, `inFlight`).

/// Whether a pass runs, which pass it is, and how many callers wait for it.
#[derive(Default)]
pub(super) struct Flight {
    pub(super) running: bool,
    // Counts finished passes, so a waiter returns when the pass it waited for ends even if another starts at once.
    pub(super) generation: u64,
    pub(super) waiting: usize,
}
