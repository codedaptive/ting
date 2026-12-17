// codechi:test zut
use super::read_identifier::read_identifier;

// Fork java.ts:579-584: `[A-Za-z_$][\w$]*`, sticky at the offset.
#[test]
fn zut_identifier_is_read_only_where_it_starts() {
    assert_eq!(read_identifier("  foo$1.bar", 2), Some("foo$1"));
    assert_eq!(read_identifier("_x(", 0), Some("_x"));
    assert_eq!(read_identifier("$", 0), Some("$"));
    assert_eq!(read_identifier("  foo", 0), None);
    assert_eq!(read_identifier("1abc", 0), None);
    assert_eq!(read_identifier("abc", 5), None);
}

// Fork java.ts:579: the regex has no `u` flag, so `\w` stops at a non-ASCII letter.
#[test]
fn zut_identifier_stops_at_non_ascii_letters() {
    assert_eq!(read_identifier("caf\u{e9}()", 0), Some("caf"));
    assert_eq!(read_identifier("\u{e9}t\u{e9}", 0), None);
}
