// codechi:test zut
use super::js_balanced_group::js_balanced_group;

/// Fork name-matcher.ts:14024-14026: a group closes two levels deep at most; no group where `open` is not, or where it
/// never closes.
#[test]
fn zut_js_balanced_group_closes_two_levels() {
    let rows: [(&str, u8, u8, Option<usize>); 6] = [
        ("(a, (b))x", b'(', b')', Some(8)),
        ("((a)(b))", b'(', b')', Some(8)),
        ("{ a: { b } }", b'{', b'}', Some(12)),
        ("(((a)))", b'(', b')', None),
        ("(a", b'(', b')', None),
        ("x(a)", b'(', b')', None),
    ];
    for (source, open, close, expected) in rows {
        assert_eq!(js_balanced_group(source.as_bytes(), 0, open, close), expected, "{source}");
    }
}
