// codechi:test zit
use super::{line_number, line_starts};

#[test]
fn counts_lines_from_one() {
    let starts = line_starts(b"ab\ncd\n");
    assert_eq!(line_number(&starts, 0), 1);
    assert_eq!(line_number(&starts, 2), 1, "the newline is on its own line");
    assert_eq!(line_number(&starts, 3), 2);
    assert_eq!(line_number(&starts, 6), 3);
    assert_eq!(line_number(&starts, 99), 3, "past the end is the last line");
}
