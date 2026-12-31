// codechi:test zit
//! Identifier and whitespace scanning primitives.

use super::ident_end::ident_end;
use super::skip_whitespace::skip_whitespace;

#[test]
fn an_identifier_is_scanned_greedily() {
    assert_eq!(ident_end("foo bar", 0), Some(3));
    assert_eq!(ident_end("$_a1-", 0), Some(4));
    assert_eq!(ident_end("x", 0), Some(1));
    assert_eq!(ident_end("ab日本 c", 0), Some(8));
    assert_eq!(ident_end("1a", 0), None);
    assert_eq!(ident_end("a b", 1), None);
    assert_eq!(ident_end("a", 1), None);
}

#[test]
fn whitespace_is_skipped() {
    assert_eq!(skip_whitespace("a  \n\tb", 1), 5);
    assert_eq!(skip_whitespace("ab", 1), 1);
    assert_eq!(skip_whitespace("a ", 1), 2);
}
