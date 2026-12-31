// codechi:test zit
use super::{fill_source_parts, SourceView, BARE_GAP_MARKER};
use crate::explore::session::ExploreLineRange;
#[test]
fn whole_parts_are_priced_with_the_same_gap_the_renderer_emits() {
    let view = SourceView::new("a\nb\nc", true);
    let parts = [
        view.render(ExploreLineRange { start: 1, end: 1 }).unwrap(),
        view.render(ExploreLineRange { start: 3, end: 3 }).unwrap(),
    ];
    let room = parts.iter().map(|p| p.text.len()).sum::<usize>() + BARE_GAP_MARKER.len();
    let (ranges, spent) = fill_source_parts(&view, &parts, room);
    assert_eq!(ranges, parts.iter().map(|p| p.range).collect::<Vec<_>>());
    assert_eq!(spent, room);
}
