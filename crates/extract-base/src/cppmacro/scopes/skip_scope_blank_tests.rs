// codechi:test zut
use super::skip_scope_blank;

#[test]
fn skips_blanks_newlines_and_comments() {
    assert_eq!(skip_scope_blank(b" \t\n// c\n/* d */ x", 0), 16);
    assert_eq!(skip_scope_blank(b"x", 0), 0);
    assert_eq!(skip_scope_blank(b" /* open", 0), 8);
    // A non-ASCII space is no blank here.
    assert_eq!(skip_scope_blank(b"\xA0x", 0), 0);
}
