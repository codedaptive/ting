// codechi:test zut
use super::truncate_at_angle;

// `'…'.replace(/<.*$/, '')`, worked by hand.
#[test]
fn cuts_at_the_first_less_than() {
    assert_eq!(truncate_at_angle("add<t>"), "add");
    assert_eq!(truncate_at_angle("map<k, v<w>>"), "map");
    assert_eq!(truncate_at_angle("run"), "run");
    assert_eq!(truncate_at_angle(""), "");
}

// `.` matches no line terminator, so a `<` before one cannot reach the end of the text.
#[test]
fn a_less_than_before_a_line_terminator_does_not_match() {
    assert_eq!(truncate_at_angle("a<b\nc"), "a<b\nc");
    assert_eq!(truncate_at_angle("a<b\nc<d"), "a<b\nc");
    assert_eq!(truncate_at_angle("a<b\u{2028}c"), "a<b\u{2028}c");
    assert_eq!(truncate_at_angle("a<b\rc<d>"), "a<b\rc");
}
