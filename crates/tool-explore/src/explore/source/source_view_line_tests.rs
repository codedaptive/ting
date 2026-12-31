// codechi:test zit
use super::SourceView;

#[test]
fn lines_are_addressed_from_one() {
    let view = SourceView::new("first\nsecond", false);
    assert_eq!(view.line(1), Some("first"));
    assert_eq!(view.line(2), Some("second"));
}

#[test]
fn line_zero_and_lines_past_the_end_are_absent() {
    let view = SourceView::new("first\nsecond", false);
    assert_eq!(view.line(0), None);
    assert_eq!(view.line(3), None);
}

#[test]
fn a_line_keeps_its_carriage_return() {
    let view = SourceView::new("a\r\nb", false);
    assert_eq!(view.line(1), Some("a\r"));
}
