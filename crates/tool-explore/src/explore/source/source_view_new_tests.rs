// codechi:test zit
use super::{source_line_cost, SourceView};

#[test]
fn a_line_number_with_more_digits_widens_its_price() {
    let text = vec!["x"; 10].join("\n");
    let view = SourceView::new(&text, true);
    assert_eq!(source_line_cost(&view, 9), 4);
    assert_eq!(source_line_cost(&view, 10), 5);
}
