// codechi:test zut
use super::js_body_end::js_body_end;

/// 4fdda779 name-matcher.ts:13871-13901: a block body to its `}`; an expression to a top-level `,` or `;`, the bracket
/// closing around it, or a line break between an operand's end and another operand's start; else the end of the code.
#[test]
fn zut_js_body_end_ends_the_body() {
    let rows: [(&str, usize, usize); 9] = [
        (" { a; } b", 0, 6),
        (" { a; ", 0, 6),
        ("x + 1, y", 0, 5),
        ("f(a, b); y", 0, 7),
        ("x) y", 0, 1),
        ("x + 1\nView", 0, 5),
        ("x + 1\n", 0, 5),
        ("x +\nView", 0, 8),
        ("a\n  .b(View", 0, 11),
    ];
    for (code, at, expected) in rows {
        assert_eq!(js_body_end(code, at), expected, "{code:?} from {at}");
    }
}
