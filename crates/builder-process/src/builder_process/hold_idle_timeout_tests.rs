// codechi:test zut
use std::time::Duration;

use super::hold_idle_timeout::hold_idle_timeout;

#[test]
fn parses_idle_milliseconds_with_zero_disabling_release() {
    let default = Some(Duration::from_secs(600));
    for (raw, expected) in [
        (None, default),
        (Some("abc"), default),
        (Some("-5"), default),
        (Some(""), default),
        (Some("inf"), default),
        (Some("NaN"), default),
        (Some("0"), None),
        (Some("1500"), Some(Duration::from_millis(1500))),
        (Some("2.9"), Some(Duration::from_millis(2))),
    ] {
        assert_eq!(hold_idle_timeout(raw), expected, "{raw:?}");
    }
}
