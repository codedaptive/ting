// codechi:test zut
use super::js_block_end::js_block_end;

/// 4fdda779 name-matcher.ts:13846-13853: the first `}` that closes more than was opened from `at`, else the end.
#[test]
fn zut_js_block_end_finds_the_closing_brace() {
    let rows: [(&str, usize, usize); 5] = [
        ("a; } b", 0, 3),
        ("{ x } }", 0, 6),
        ("{ x }", 0, 5),
        ("var V = 1; f(V)", 0, 15),
        ("} x }", 1, 4),
    ];
    for (code, at, expected) in rows {
        assert_eq!(js_block_end(code, at), expected, "{code:?} from {at}");
    }
}
