// codechi:test zut
use super::resolve_fresh_timeout_ms;

#[test]
fn parses_trimmed_digits_and_caps_large_values() {
    for (input, expected) in [
        (None, 30_000),
        (Some("1500"), 1_500),
        (Some(" 42 "), 42),
        (Some("-1"), 30_000),
        (Some("1.5"), 30_000),
        (Some("abc"), 30_000),
        (Some(""), 30_000),
        (Some("999999"), 600_000),
    ] {
        assert_eq!(resolve_fresh_timeout_ms(input), expected, "input {input:?}");
    }
}
