// codechi:test zut
//! `line_at`: a 1-based line's text, empty for line 0 and past the end.

use super::line_at::line_at;

#[test]
fn zut_line_at_reads_one_based_lines() {
    let lines = vec!["first".to_owned(), "second".to_owned()];
    for (line, expected) in [(0, ""), (1, "first"), (2, "second"), (3, "")] {
        assert_eq!(line_at(&lines, line), expected, "line {line}");
    }
}
