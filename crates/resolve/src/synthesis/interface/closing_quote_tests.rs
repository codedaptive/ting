// codechi:test zut
//! `closing_quote` (4fdda779, override-parameters.ts:404-410).

use super::closing_quote::closing_quote;

#[test]
fn closing_quote_finds_the_quote_closing_the_literal() {
    for (text, expected) in [
        ("\"ab\"x", 3),
        ("\"a\\\"b\"", 5),
        ("'c'", 2),
        ("'\\''", 3),
        ("\"abc", 3),
    ] {
        assert_eq!(closing_quote(text.as_bytes(), 0), expected, "{text}");
    }
}
