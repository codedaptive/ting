// codechi:test zit
use super::SourceView;
use crate::explore::session::ExploreLineRange;

#[test]
fn an_unnumbered_render_is_the_raw_disk_slice() {
    let view = SourceView::new("a\nb\nc", false);
    let part = view.render(ExploreLineRange { start: 2, end: 3 }).unwrap();
    assert_eq!(part.range, ExploreLineRange { start: 2, end: 3 });
    assert_eq!(part.text, "b\nc");
}

#[test]
fn a_numbered_render_numbers_from_the_requested_line() {
    let view = SourceView::new("a\nb\nc", true);
    let part = view.render(ExploreLineRange { start: 2, end: 3 }).unwrap();
    assert_eq!(part.text, "2\tb\n3\tc");
}
