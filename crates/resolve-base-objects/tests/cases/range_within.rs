//! `range_within`: lines first, then columns on a shared first or last line.

use resolve_base_objects::range_within;
use shared_model::fixtures::node;
use ::shared_model::Language;
use ::shared_model::Node;
use ::shared_model::NodeKind;

fn span((start_line, start_column): (u32, u32), (end_line, end_column): (u32, u32)) -> Node {
    let mut n = node("n", NodeKind::Function, "n", "n", "a.js", Language::Javascript, start_line);
    (n.end_line, n.start_column, n.end_column) = (end_line, start_column, end_column);
    n
}

#[test]
fn zut_range_within_by_lines_then_columns() {
    let outer = span((2, 4), (5, 8));
    for (start, end, expected) in [
        ((3, 0), (4, 99), true),
        ((2, 4), (5, 8), true),
        ((5, 0), (5, 8), true),
        ((2, 3), (3, 0), false),
        ((5, 0), (5, 9), false),
        ((1, 9), (3, 0), false),
        ((3, 0), (6, 0), false),
    ] {
        assert_eq!(range_within(&span(start, end), &outer), expected, "{start:?}-{end:?}");
    }
}
