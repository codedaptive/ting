// codechi:test zut
use super::line_starts;

#[test]
fn starts_after_each_newline_only() {
    assert_eq!(line_starts(b""), vec![0]);
    assert_eq!(line_starts(b"a\nbc\r\nd\re\n"), vec![0, 2, 6, 10]);
}
