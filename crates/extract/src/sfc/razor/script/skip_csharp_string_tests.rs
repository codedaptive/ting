// codechi:test zut
//! Fork `skipString` cases.
use super::skip_csharp_string::skip_csharp_string;

#[test]
fn skips_escapes_and_verbatim_doubled_quotes() {
    assert_eq!(skip_csharp_string(b"\"a\\\"b\"!", 0), 6);
    assert_eq!(skip_csharp_string(b"@\"a\"\"b\"!", 1), 7);
}
#[test]
fn ordinary_string_stops_at_newline_or_end() {
    assert_eq!(skip_csharp_string(b"\"a\nb", 0), 2);
    assert_eq!(skip_csharp_string(b"\"abc", 0), 4);
}
