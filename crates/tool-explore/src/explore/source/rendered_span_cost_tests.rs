// codechi:test zit
use super::{rendered_span_cost, SourceView};

#[test]
fn an_unnumbered_span_is_priced_as_its_text_without_the_final_newline() {
    let view = SourceView::new("ab\ncd", false);
    assert_eq!(rendered_span_cost(&view, 1, 2), 5);
}

#[test]
fn a_numbered_span_is_priced_as_the_numbered_text_it_renders() {
    let view = SourceView::new("ab\ncd", true);
    assert_eq!(rendered_span_cost(&view, 1, 2), 9);
}

#[test]
fn a_span_past_the_end_is_clipped_to_the_real_lines() {
    let view = SourceView::new("ab\ncd", false);
    assert_eq!(rendered_span_cost(&view, 1, 9), 5);
}

#[test]
fn an_empty_or_reversed_span_costs_nothing() {
    let view = SourceView::new("ab\ncd", false);
    assert_eq!(rendered_span_cost(&view, 2, 1), 0);
}
