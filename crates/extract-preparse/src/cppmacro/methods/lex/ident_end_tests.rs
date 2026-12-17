// codechi:test zut
use super::ident_end;

#[test]
fn reads_ascii_identifiers_only() {
    assert_eq!(ident_end(b"_a1::b", 0), Some(3));
    assert_eq!(ident_end(b"1a", 0), None);
    assert_eq!(ident_end(b"$a", 0), None);
    assert_eq!(ident_end(b"a\xFF", 0), Some(1));
    assert_eq!(ident_end(b"a", 1), None);
}
