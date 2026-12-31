// codechi:test zut
use std::time::Duration;

use super::deadline_setting::deadline_setting;

#[test]
fn only_positive_whole_milliseconds_override_the_default() {
    for (raw, expected) in [
        (None, 80),
        (Some(""), 80),
        (Some(" 17 "), 17),
        (Some("0"), 80),
        (Some("-1"), 80),
        (Some("3.4"), 80),
        (Some("bad"), 80),
    ] {
        assert_eq!(deadline_setting(raw, Duration::from_millis(80)), Duration::from_millis(expected), "{raw:?}");
    }
}
