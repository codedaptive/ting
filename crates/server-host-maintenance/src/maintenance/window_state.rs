//! One lock orders window entry, completion, and stopping against each other.

/// A stop either precedes the record write or observes it complete; builder calls never hold this lock.
pub(super) struct WindowState {
    pub(super) stopped: bool,
    pub(super) running: bool,
    pub(super) last_finish: Option<u64>,
    pub(super) not_before: u64,
}
