// codechi:test zut
use super::first_code_char_after;

#[test]
fn skips_blank_lines_and_comments() {
    let lines: Vec<&[u8]> = vec![b"  ", b"// note", b"/* a", b" b */ /* c */", b"  class X;"];
    assert_eq!(first_code_char_after(&lines), Some(b'c'));
    let after_close: Vec<&[u8]> = vec![b"/* a */ + 1"];
    assert_eq!(first_code_char_after(&after_close), Some(b'+'));
    let none: Vec<&[u8]> = vec![b"", b"// only"];
    assert_eq!(first_code_char_after(&none), None);
}
