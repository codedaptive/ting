use std::time::{Duration, Instant};

pub(super) fn measurement_budget_left(
    timeout: Duration,
    start: Instant,
    wall: Instant,
    clock: &(dyn Fn() -> Instant + Sync),
) -> Option<Duration> {
    let elapsed = clock().saturating_duration_since(start).max(wall.elapsed());
    timeout.checked_sub(elapsed).filter(|left| !left.is_zero())
}
