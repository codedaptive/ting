#[path = "cases/centered_window_of.rs"]
mod centered_window_of;
#[path = "cases/head_window_of.rs"]
mod head_window_of;
#[path = "cases/prove_emitted_ranges.rs"]
mod prove_emitted_ranges;
#[path = "cases/rendered_span_cost.rs"]
mod rendered_span_cost;
#[path = "cases/window_to_ceiling.rs"]
mod window_to_ceiling;

#[test]
fn inclusive_ranges_keep_original_bytes() {
    use tool_explore_session::ExploreLineRange as Range;
    use tool_explore_source::{render_source_range, SourceView};
    let raw = "α\r\n  two\n";
    let view = SourceView::new(raw, false);
    for (start, end) in [(0, 1), (2, 1), (4, 4)] {
        assert!(view.render(Range { start, end }).is_none());
        assert!(render_source_range(raw, Range { start, end }, true).is_none());
    }
    let all = render_source_range(raw, Range { start: 1, end: 99 }, false).unwrap();
    assert_eq!(all.text, raw);
    assert_eq!(all.range.end, 3);
    let line = render_source_range(raw, Range { start: 2, end: 2 }, true).unwrap();
    assert_eq!(line.text, "2\t  two");
    assert_eq!(SourceView::new("", false).line(1), Some(""));
}
