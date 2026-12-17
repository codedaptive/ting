// codechi:test zut
use super::vb_close_paren;

// Fork vbnet-receivers.ts:114-122.
#[test]
fn zut_vb_close_paren_finds_matching_close() {
    let rows = [
        ("(a(b)c)", 0, Some(6)),
        ("f(a, (b)) + g(c)", 1, Some(8)),
        ("x(a)", 0, Some(3)),
        ("(a", 0, None),
        (")(", 0, None),
        ("()", 5, None),
    ];
    for (text, open, want) in rows {
        assert_eq!(vb_close_paren(text, open), want, "{text} {open}");
    }
}
