// codechi:test zut
use super::js_name_at::js_name_at;

/// Fork name-matcher.ts:14046: the name at the offset with no `[\w$]` after it.
#[test]
fn zut_js_name_at_needs_the_whole_name() {
    let rows: [(&str, usize, bool); 6] =
        [("x = 1", 0, true), ("x", 0, true), ("x.y", 0, true), ("a x", 2, true), ("xy", 0, false), ("x$", 0, false)];
    for (source, at, expected) in rows {
        assert_eq!(js_name_at(source.as_bytes(), at, "x"), expected, "{source} at {at}");
    }
}
