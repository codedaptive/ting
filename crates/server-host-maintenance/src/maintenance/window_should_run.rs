//! The daily window is due by age, prefers quiet, and cannot be postponed forever.

// Daily work is measured from completion, not a wall-clock hour, to catch up after sleep.
pub(super) const DAY: u64 = 24 * 60 * 60 * 1_000;
// Half an hour without a client call keeps routine maintenance away from active sessions.
pub(super) const QUIET: u64 = 30 * 60 * 1_000;
// Two days bounds postponement on machines whose clients never become quiet.
pub(super) const CAP: u64 = 2 * DAY;

/// A window is due a day after the last finish, or at start without a record. It runs after 30
/// quiet minutes or at the cap: 48 hours after the finish, or one day after start without a record.
/// All timestamps are epoch milliseconds.
pub fn window_should_run(
    last_finish_ms: Option<u64>,
    started_at_ms: u64,
    last_call_ms: u64,
    now_ms: u64,
) -> bool {
    let due_at = last_finish_ms.map_or(started_at_ms, |finish| finish.saturating_add(DAY));
    let cap = last_finish_ms.map_or_else(|| started_at_ms.saturating_add(DAY), |finish| finish.saturating_add(CAP));
    now_ms >= due_at && (now_ms >= last_call_ms.saturating_add(QUIET) || now_ms >= cap)
}
