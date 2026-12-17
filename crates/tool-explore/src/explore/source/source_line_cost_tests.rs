// codechi:test zit
use super::{source_line_cost, SourceView};

#[test]
fn a_numbered_line_costs_its_text_its_number_a_tab_and_a_newline() {
    let view = SourceView::new("abc\nde", true);
    assert_eq!(source_line_cost(&view, 1), 6);
    assert_eq!(source_line_cost(&view, 2), 5);
}

#[test]
fn an_unnumbered_line_costs_its_text_and_a_newline() {
    let view = SourceView::new("abc\nde", false);
    assert_eq!(source_line_cost(&view, 1), 4);
    assert_eq!(source_line_cost(&view, 2), 3);
}

#[test]
fn a_surrogate_pair_costs_two_units_as_javascript_counts_them() {
    let view = SourceView::new("a😀", false);
    assert_eq!(source_line_cost(&view, 1), 4);
}

#[test]
fn a_line_outside_the_file_costs_nothing() {
    let view = SourceView::new("abc", false);
    assert_eq!(source_line_cost(&view, 0), 0);
    assert_eq!(source_line_cost(&view, 2), 0);
}
