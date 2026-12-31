// codechi:test zut
//! The end of a line comment.

use super::skip_line::skip_line;

#[test]
fn stops_at_the_newline_or_the_end() {
    assert_eq!(skip_line(b"// a\nb", 0), 4);
    assert_eq!(skip_line(b"// a", 0), 4);
    assert_eq!(skip_line(b"\n", 0), 0);
}
