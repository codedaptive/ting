// codechi:test zut
use super::go_closing_bracket;

#[test]
fn closes_past_strings_runes_and_comments() {
    // Fork name-matcher.ts:26709-26730.
    let rows = [
        ("(a[b]{c})", 0, Some(8)),
        ("f(\")\", ')')", 1, Some(10)),
        ("(`)`)", 0, Some(4)),
        ("(a // )\n)", 0, Some(8)),
        ("(a /* ) */ )", 0, Some(11)),
        ("(a", 0, None),
        ("(`", 0, None),
        ("(/* )", 0, None),
    ];
    for (text, open, want) in rows {
        assert_eq!(go_closing_bracket(text, open), want, "{text:?}");
    }
}
