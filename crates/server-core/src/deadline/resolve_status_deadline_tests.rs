// codechi:test zut
use super::{resolve_status_deadline, STATUS_DEADLINE_ENV};
use std::time::Duration;

#[test]
fn deadline_resolve_status_deadline() {
    assert_eq!(STATUS_DEADLINE_ENV, "CCTING_STATUS_DEADLINE_MS");
    for (value, ms) in [(Some("250"), 250), (Some("0"), 0), (None, 2000), (Some(""), 2000), (Some("abc"), 2000), (Some("-5"), 2000), (Some("1.5"), 2000)] {
        assert_eq!(resolve_status_deadline(value), Duration::from_millis(ms), "{value:?}");
    }
}
