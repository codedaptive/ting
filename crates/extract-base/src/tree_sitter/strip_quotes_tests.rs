// codechi:test zut
//! One quote off each end, as `/^["']|["']$/g` removes.

use super::strip_quotes;

#[test]
fn zut_strip_quotes_removes_one_quote_from_each_end() {
    for (text, expected) in [
        ("\"Base\"", "Base"),
        ("'x.cfm'", "x.cfm"),
        ("\"mixed'", "mixed"),
        ("bare", "bare"),
        ("\"\"", ""),
        ("\"", ""),
        ("\"\"inner\"\"", "\"inner\""),
    ] {
        assert_eq!(strip_quotes(text), expected, "{text}");
    }
}
