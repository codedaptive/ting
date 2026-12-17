// codechi:test zit
//! Braced lists and the `from` clause that follows them.

use super::parse_braced_list::parse_braced_list;
use super::parse_from_clause::parse_from_clause;

#[test]
fn a_braced_list_stops_at_the_first_brace() {
    assert_eq!(parse_braced_list("{ a, b } from", 0), Some((" a, b ", 8)));
    assert_eq!(parse_braced_list("x{a}", 1), Some(("a", 4)));
}

#[test]
fn an_empty_unclosed_or_nested_list_is_none() {
    assert_eq!(parse_braced_list("{}", 0), None);
    assert_eq!(parse_braced_list("{ a ", 0), None);
    assert_eq!(parse_braced_list("{ a { b }", 0), None);
    assert_eq!(parse_braced_list("a", 0), None);
}

#[test]
fn a_from_clause_reads_the_source_up_to_any_quote() {
    assert_eq!(parse_from_clause("from './a'", 0), Some(("./a".into(), 10)));
    assert_eq!(
        parse_from_clause("from\n\"@s/x\";", 0),
        Some(("@s/x".into(), 11))
    );
    assert_eq!(parse_from_clause("from'x\"", 0), Some(("x".into(), 7)));
    assert_eq!(parse_from_clause("xx from 'y'", 3), Some(("y".into(), 11)));
}

#[test]
fn a_malformed_from_clause_is_none() {
    assert_eq!(parse_from_clause("from ''", 0), None);
    assert_eq!(parse_from_clause("from x", 0), None);
    assert_eq!(parse_from_clause("from 'x", 0), None);
    assert_eq!(parse_from_clause("form 'x'", 0), None);
}
