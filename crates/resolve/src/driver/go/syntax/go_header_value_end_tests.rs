// codechi:test zut
use super::go_header_value_end;

#[test]
fn ends_at_semicolon_block_line_end_or_outer_bracket() {
    // Fork name-matcher.ts:27827-27837.
    let rows = [
        ("err := f(); err != nil {", 6, 10),
        ("v := g() {", 4, 9),
        ("x := m[k]\n", 4, 9),
        ("(x := y)", 4, 7),
        ("x := 1", 4, 6),
    ];
    for (code, at, want) in rows {
        assert_eq!(go_header_value_end(code, at), want, "{code:?}");
    }
}
