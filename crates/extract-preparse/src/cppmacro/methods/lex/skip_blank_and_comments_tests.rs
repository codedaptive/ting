// codechi:test zut
use super::skip_blank_and_comments;

#[test]
fn skips_whitespace_and_both_comment_kinds() {
    assert_eq!(skip_blank_and_comments(b"M /* a */ // b\n (x)", 1), 16);
    assert_eq!(skip_blank_and_comments(b"M(", 1), 1);
    assert_eq!(skip_blank_and_comments(b"M // b", 1), 6);
    // No continuation: the next line is code.
    assert_eq!(skip_blank_and_comments(b"M // b\\\n(", 1), 8);
}
