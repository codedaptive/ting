// codechi:test zut
use std::time::Duration;

use super::exit_grace::exit_grace;

#[test]
fn a_whole_number_of_milliseconds_is_taken() {
    assert_eq!(exit_grace(Some("1500")), Duration::from_millis(1500));
    assert_eq!(exit_grace(Some(" 0 ")), Duration::ZERO);
}

#[test]
fn anything_else_is_thirty_seconds() {
    for raw in [None, Some(""), Some("  "), Some("-1"), Some("1.5"), Some("soon")] {
        assert_eq!(exit_grace(raw), Duration::from_secs(30), "{raw:?}");
    }
}
