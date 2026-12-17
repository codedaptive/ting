// codechi:test zut
use super::idle_exit_reason;
use std::time::{Duration, Instant};

#[test]
fn idle_exit_reason_obeys_the_deadline_and_state_directory_precedence() {
    let base = Instant::now();
    for (label, seconds, since, empty, exists, standing, expected) in [
        ("early", 86_399, Some(base), true, true, false, None),
        ("deadline", 86_400, Some(base), true, true, false, Some("idle")),
        ("late", 86_401, Some(base), true, true, false, Some("idle")),
        ("client", 86_401, None, true, true, false, None),
        ("building", 86_401, Some(base), false, true, false, None),
        ("standing", 86_401, Some(base), true, true, true, None),
        ("gone", 86_401, Some(base), true, false, false, Some("state dir gone")),
        ("gone while busy", 0, None, false, false, true, Some("state dir gone")),
    ] {
        assert_eq!(
            idle_exit_reason(base + Duration::from_secs(seconds), since, empty, exists, standing),
            expected,
            "{label}"
        );
    }
}
