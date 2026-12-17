// codechi:test zut
use super::line_ranges;

#[test]
fn splits_as_javascript_split_newline() {
    assert_eq!(line_ranges(b""), vec![(0, 0)]);
    assert_eq!(line_ranges(b"a\r\nbc\n"), vec![(0, 2), (3, 5), (6, 6)]);
}
