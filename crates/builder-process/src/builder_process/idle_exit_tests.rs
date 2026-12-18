// codechi:test zut
use std::time::Duration;

use super::idle_exit::idle_exit;

#[test]
fn idle_exit_accepts_non_negative_milliseconds_or_defaults_to_sixty_seconds() {
    for (raw, ms) in [
        (None, 60_000),
        (Some(""), 60_000),
        (Some(" 250 "), 250),
        (Some("0"), 0),
        (Some("abc"), 60_000),
        (Some("-5"), 60_000),
    ] {
        assert_eq!(idle_exit(raw), Duration::from_millis(ms), "{raw:?}");
    }
}
