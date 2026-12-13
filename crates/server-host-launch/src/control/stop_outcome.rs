//! What stopping the server found.

/// The outcome of `stop_server`, as the fork's `StopOutcome`: `NotRunning` (no lock, or its process is gone),
/// `Stopped` (signalled, and it exited), `Kept` (an only-if-older stop found the same, a newer or an unknown
/// release; not signalled), `StillRunning` (signalled, still alive after the wait; never escalated to SIGKILL)
/// or `Unverified` (a live process holds the lock but did not answer as its server; not signalled, it may be a
/// reused pid).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StopOutcome {
    NotRunning,
    Stopped,
    Kept,
    StillRunning,
    Unverified,
}
