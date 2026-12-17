// codechi:test zut
use super::dart_group_close;

#[test]
fn zut_dart_group_close_matches_nested_parentheses() {
    assert_eq!(dart_group_close("(a(b)c)", 0), Some(6));
    assert_eq!(dart_group_close("(a(b)", 0), None);
}

#[test]
fn zut_dart_group_close_enforces_window() {
    assert_eq!(dart_group_close(&format!("({})", " ".repeat(7998)), 0), Some(7999));
    assert_eq!(dart_group_close(&format!("({})", " ".repeat(7999)), 0), None);
}
