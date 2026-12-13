use tool_explore_source::{rendered_span_cost, source_line_cost, SourceView};

#[test]
fn source_costs_count_utf16_units_and_only_the_newlines_inside_a_span() {
    for numbered in [true, false] {
        let view = SourceView::new("a😀\nb\n", numbered);
        let prefix = if numbered { 2 } else { 0 };
        assert_eq!(view.line_count(), 3);
        for (line, text, cost) in [
            (0, None, 0),
            (1, Some("a😀"), 4 + prefix),
            (2, Some("b"), 2 + prefix),
            (3, Some(""), 1 + prefix),
            (4, None, 0),
        ] {
            assert_eq!(view.line(line), text);
            assert_eq!(source_line_cost(&view, line), cost);
        }
        assert_eq!(rendered_span_cost(&view, 1, 2), 5 + prefix * 2);
        assert_eq!(rendered_span_cost(&view, 1, 9), 6 + prefix * 3);
        assert_eq!(rendered_span_cost(&view, 2, 1), 0);
    }
}
