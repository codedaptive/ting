// codechi:test zut
//! `arguments_at` (4fdda779 tier-synthesizer.ts:121-153).

use super::arguments_at;

#[test]
fn zut_arguments_at_splits_at_top_level_commas() {
    for (source, expected) in [
        (
            "f(a, g(b, c), [d, e])",
            Some(vec!["a", "g(b, c)", "[d, e]"]),
        ),
        ("f()", Some(vec![""])),
        (
            "f(\"x,y\", 'p,q', `r,${s}`)",
            Some(vec!["\"x,y\"", "'p,q'", "`r,${s}`"]),
        ),
        ("f(a, , b)", Some(vec!["a", "b"])),
        (
            "f(url, HttpMethod.GET, null)",
            Some(vec!["url", "HttpMethod.GET", "null"]),
        ),
        ("f(a", None),
    ] {
        assert_eq!(arguments_at(source, 1), expected, "{source}");
    }
}
