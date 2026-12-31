// codechi:test zut
use super::line_comment_end;

#[test]
fn ends_at_the_newline_unless_a_backslash_continues_it() {
    assert_eq!(line_comment_end(b"// a\nb", 2), 4);
    assert_eq!(line_comment_end(b"// a\\\nb\nc", 2), 7);
    assert_eq!(line_comment_end(b"// a\\\r\nb\r\nc", 2), 9);
    assert_eq!(line_comment_end(b"// a", 2), 4);
}
