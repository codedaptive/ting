use std::time::{Duration, Instant};

pub(super) fn idle_remaining(
    since: &mut Option<Instant>,
    idle: bool,
    now: Instant,
    limit: Duration,
) -> Option<Duration> {
    if !idle {
        *since = None;
        return None;
    }
    Some(limit.saturating_sub(now.duration_since(*since.get_or_insert(now))))
}
