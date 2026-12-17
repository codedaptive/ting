// codechi:test zut
use super::strip_line_comment;

#[test]
fn drops_a_comment_that_runs_to_the_end() {
    assert_eq!(strip_line_comment(b"int x; // note"), b"int x; ");
    assert_eq!(strip_line_comment(b"no comment"), b"no comment");
}

#[test]
fn keeps_a_comment_followed_by_a_carriage_return() {
    // JavaScript's `.` does not match `\r`, so `/\/\/.*$/` finds no match on a CRLF line.
    assert_eq!(strip_line_comment(b"int x; // note\r"), b"int x; // note\r");
}
