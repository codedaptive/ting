use std::time::{Duration, Instant};

const IDLE_LIMIT: Duration = Duration::from_secs(24 * 60 * 60);

pub fn idle_exit_reason(
    now: Instant,
    clients_empty_since: Option<Instant>,
    queue_empty: bool,
    state_dir_exists: bool,
    standing: bool,
) -> Option<&'static str> {
    if !state_dir_exists {
        return Some("state dir gone");
    }
    if standing || !queue_empty {
        return None;
    }
    (now.duration_since(clients_empty_since?) >= IDLE_LIMIT).then_some("idle")
}
