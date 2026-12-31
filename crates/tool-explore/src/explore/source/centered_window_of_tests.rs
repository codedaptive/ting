// codechi:test zit
use super::{centered_window_of, SourceView};
use crate::explore::session::ExploreLineRange;

// Ten lines of four characters: each costs 5 units unnumbered.
const TEN: &str = "xxxx\nxxxx\nxxxx\nxxxx\nxxxx\nxxxx\nxxxx\nxxxx\nxxxx\nxxxx";

fn span(start: u32, end: u32) -> ExploreLineRange {
    ExploreLineRange { start, end }
}

#[test]
fn it_grows_below_then_above_the_focus_while_the_room_holds() {
    let view = SourceView::new(TEN, false);
    assert_eq!(centered_window_of(&view, 5, 1, 10, 15), Some(span(4, 6)));
}

#[test]
fn it_never_leaves_its_host_bounds() {
    let view = SourceView::new(TEN, false);
    assert_eq!(centered_window_of(&view, 5, 4, 6, 1000), Some(span(4, 6)));
}

#[test]
fn a_focus_outside_its_bounds_has_no_window() {
    let view = SourceView::new(TEN, false);
    assert_eq!(centered_window_of(&view, 2, 4, 6, 1000), None);
}
