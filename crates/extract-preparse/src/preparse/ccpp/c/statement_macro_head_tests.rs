// codechi:test zut
use super::statement_macro_head;

#[test]
fn finds_lowercase_or_capital_macro_heads() {
    assert_eq!(statement_macro_head(b"  ql_foreach(it, q, link) {"), Some((2, 12)));
    assert_eq!(statement_macro_head(b"\tPG_FOREACH (reg) {"), Some((1, 12)));
    assert_eq!(statement_macro_head(b"  _FOO(x)"), Some((2, 6)));
}

#[test]
fn rejects_keywords_pascal_case_and_column_zero() {
    for line in [&b"  if (x) {"[..], b"  Widget(int a) {", b"foo(x) {", b"  foo = bar(x);"] {
        assert_eq!(statement_macro_head(line), None);
    }
}
