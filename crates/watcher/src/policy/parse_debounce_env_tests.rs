// codechi:test zut
use std::time::Duration;

use super::parse_debounce_env;

#[test]
fn whole_milliseconds_in_range() {
    assert_eq!(parse_debounce_env(Some("500")), Some(Duration::from_millis(500)));
    assert_eq!(parse_debounce_env(Some(" 750 ")), Some(Duration::from_millis(750)));
    assert_eq!(parse_debounce_env(Some("100")), Some(Duration::from_millis(100)));
    assert_eq!(parse_debounce_env(Some("60000")), Some(Duration::from_millis(60_000)));
    assert_eq!(parse_debounce_env(Some("5e2")), Some(Duration::from_millis(500)));
}

#[test]
fn anything_else_falls_back_to_the_default() {
    for raw in [None, Some(""), Some("   "), Some("abc"), Some("99"), Some("60001"), Some("0"), Some("-500"), Some("250.5"), Some("NaN"), Some("inf")] {
        assert_eq!(parse_debounce_env(raw), None, "{raw:?}");
    }
}
