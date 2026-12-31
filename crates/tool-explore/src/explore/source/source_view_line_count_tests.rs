// codechi:test zit
use super::SourceView;

#[test]
fn every_newline_separated_piece_is_a_line() {
    assert_eq!(SourceView::new("a\nb", false).line_count(), 2);
}

#[test]
fn a_trailing_newline_leaves_an_empty_last_line() {
    assert_eq!(SourceView::new("a\n", false).line_count(), 2);
}
