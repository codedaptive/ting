//! Who a server lock's holder is.

/// The verdict on a server lock another candidate holds (`judge_lock_holder`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LockHolder {
    /// A live server holds it (or one still starting): this candidate is redundant.
    Serving,
    /// No server holds it: the lock may be cleared and taken. `disproved_live` says its pid is alive but was
    /// shown not to be this state dir's server, so the clear must be allowed past a live pid.
    Stale { disproved_live: bool },
}
