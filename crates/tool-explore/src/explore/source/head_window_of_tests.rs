// codechi:test zit
use super::{head_window_of, SourceView};
use crate::explore::session::ExploreLineRange;

// Each line costs 5 units unnumbered: four characters and the newline.
const TEXT: &str = "aaaa\nbbbb\ncccc";

fn span(start: u32, end: u32) -> ExploreLineRange {
    ExploreLineRange { start, end }
}

#[test]
fn a_room_that_holds_two_whole_lines_takes_two() {
    let view = SourceView::new(TEXT, false);
    assert_eq!(head_window_of(&view, span(1, 3), 10, 1), Some(span(1, 2)));
}

#[test]
fn a_line_that_overflows_the_room_is_left_out() {
    let view = SourceView::new(TEXT, false);
    assert_eq!(head_window_of(&view, span(1, 3), 9, 1), Some(span(1, 1)));
}

#[test]
fn the_minimum_lines_are_kept_even_past_the_room() {
    let view = SourceView::new(TEXT, false);
    assert_eq!(head_window_of(&view, span(1, 3), 0, 2), Some(span(1, 2)));
}

#[test]
fn a_start_past_the_end_has_no_window() {
    let view = SourceView::new(TEXT, false);
    assert_eq!(head_window_of(&view, span(9, 9), 100, 1), None);
}
