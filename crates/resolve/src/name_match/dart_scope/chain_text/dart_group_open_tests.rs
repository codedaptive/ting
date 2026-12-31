// codechi:test zut
use super::dart_group_open;

#[test]
fn zut_dart_group_open_skips_nested_groups_and_braces() {
    assert_eq!(dart_group_open("(f(x), {y: z}, target)", 15), Some(0));
}

#[test]
fn zut_dart_group_open_stops_at_statement_or_unmatched_brace() {
    assert_eq!(dart_group_open("(x; target", 10), None);
    assert_eq!(dart_group_open("(x { target", 11), None);
}

#[test]
fn zut_dart_group_open_enforces_window() {
    assert_eq!(dart_group_open(&format!("({}", " ".repeat(3998)), 3999), Some(0));
    assert_eq!(dart_group_open(&format!("({}", " ".repeat(3999)), 4000), None);
}
