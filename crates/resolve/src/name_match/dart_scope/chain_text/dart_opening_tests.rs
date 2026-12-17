// codechi:test zut
use super::dart_opening;

#[test]
fn zut_dart_opening_matches_nested_brackets() {
    assert_eq!(dart_opening("(a(b)c)", 6, '(', ')', 20), Some(0));
}

#[test]
fn zut_dart_opening_excludes_its_limit() {
    assert_eq!(dart_opening("(abc)", 4, '(', ')', 5), Some(0));
    assert_eq!(dart_opening("(abc)", 4, '(', ')', 4), None);
}

#[test]
fn zut_dart_opening_angle_brackets_stop_at_statement_delimiters() {
    for text in ["<a;b>", "<a{b>", "<a}b>", "<a=b>"] {
        assert_eq!(dart_opening(text, 4, '<', '>', 20), None);
    }
}
