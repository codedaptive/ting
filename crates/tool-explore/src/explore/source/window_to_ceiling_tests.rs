// codechi:test zit
use super::{window_to_ceiling, SourcePart, SourceView};
use crate::explore::session::ExploreLineRange;

fn ranges(parts: &[SourcePart]) -> Vec<ExploreLineRange> {
    parts.iter().map(|p| p.range).collect()
}

#[test]
fn a_part_that_fits_the_ceiling_is_emitted_whole() {
    let view = SourceView::new("a\nb\nc", false);
    let parts = [view.render(ExploreLineRange { start: 1, end: 3 }).unwrap()];
    let out = window_to_ceiling(&view, &parts, 1000, &[]);
    assert_eq!(ranges(&out), [ExploreLineRange { start: 1, end: 3 }]);
}

#[test]
fn an_empty_fill_falls_back_to_the_head_of_the_first_part() {
    let view = SourceView::new("a\nb\nc", false);
    let parts = [view.render(ExploreLineRange { start: 1, end: 3 }).unwrap()];
    let out = window_to_ceiling(&view, &parts, 0, &[]);
    assert_eq!(ranges(&out).first().map(|r| r.start), Some(1));
}

#[test]
fn a_focus_line_outside_every_part_is_ignored() {
    let view = SourceView::new("a\nb\nc\nd\ne\nf\ng\nh\ni\nj", false);
    let parts = [view.render(ExploreLineRange { start: 1, end: 2 }).unwrap()];
    let out = window_to_ceiling(&view, &parts, 1000, &[9]);
    assert_eq!(ranges(&out), [ExploreLineRange { start: 1, end: 2 }]);
}

#[test]
fn a_far_focus_line_keeps_a_window_around_it_inside_the_ceiling() {
    let text = (1..=200)
        .map(|i| format!("L{i:03}"))
        .collect::<Vec<_>>()
        .join("\n");
    let view = SourceView::new(&text, false);
    let parts = [view
        .render(ExploreLineRange { start: 1, end: 200 })
        .unwrap()];
    let out = window_to_ceiling(&view, &parts, 600, &[150]);
    let kept = ranges(&out);
    assert!(kept.iter().any(|r| r.start <= 150 && 150 <= r.end));
    assert!(kept.iter().all(|r| r.end < 200));
}
