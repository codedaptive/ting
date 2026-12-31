// codechi:test zut
use super::pattern_refusal::pattern_refusal;

#[test]
fn pattern_refusal_names_the_pattern_and_the_message_and_suggests_fixed() {
    for (pattern, message, expected) in [
        (
            "(",
            "Invalid regular expression: /(/: Unterminated group",
            "invalid pattern \"(\": Invalid regular expression: /(/: Unterminated group. Fix the regex, or pass fixed: true to search for it literally.",
        ),
        (
            "(a)\\1",
            "backreferences are not supported",
            "invalid pattern \"(a)\\1\": backreferences are not supported. Fix the regex, or pass fixed: true to search for it literally.",
        ),
    ] {
        assert_eq!(pattern_refusal(pattern, message), expected, "pattern {pattern:?}");
    }
}
