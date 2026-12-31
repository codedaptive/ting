// codechi:test zut
use super::js_for_statement_open_at_end::js_for_statement_open_at_end;

/// 4fdda779 name-matcher.ts:13907-13917: open while the head is, or while the statement after its `)` is.
#[test]
fn zut_js_for_statement_open_at_end_reads_head_and_statement() {
    let rows: [(&str, bool); 6] = [
        ("let V = 0; V < n; V++) { f(V", true),
        ("let V = 0; V < n; V++) { f(); } g(V", false),
        ("const V of xs) f(V", true),
        ("const V of xs) f(); g(V", false),
        ("let V = 0; V < ", true),
        ("const V of xs] f(V", false),
    ];
    for (code, expected) in rows {
        assert_eq!(js_for_statement_open_at_end(code, 0), expected, "{code:?}");
    }
}
