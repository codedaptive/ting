// codechi:test zut
//! `closing_bracket` (4fdda779, override-parameters.ts:392-402).

use super::closing_bracket::closing_bracket;

#[test]
fn closing_bracket_finds_the_bracket_closing_the_group() {
    for (text, open, expected) in [
        ("(a(b)c)", 0, Some(6)),
        ("[x]", 0, Some(2)),
        ("f(a, {b})", 1, Some(8)),
        ("(\")\")", 0, Some(4)),
        ("(')')", 0, Some(4)),
        ("(a", 0, None),
    ] {
        assert_eq!(closing_bracket(text.as_bytes(), open), expected, "{text}");
    }
}
