// codechi:test zit
//! The expression containing a synthesized position: the last one starting at or before it.

use super::{tag_expression_at, TagExpression};

fn expr(row: u32, text_column: u32, scope: &str) -> TagExpression {
    TagExpression { start_byte: 0, end_byte: 1, row, column: 0, text_column, scope_id: scope.into() }
}

#[test]
fn zut_finds_the_last_expression_starting_at_or_before_the_position() {
    let exprs = [expr(2, 0, "a"), expr(2, 6, "b"), expr(4, 0, "c"), expr(7, 3, "d")];
    let scope = |row, column| tag_expression_at(&exprs, row, column).map(|e| e.scope_id.as_str());
    assert_eq!(scope(2, 0), Some("a"));
    assert_eq!(scope(2, 5), Some("a"));
    assert_eq!(scope(2, 6), Some("b"));
    assert_eq!(scope(3, 0), Some("b"));
    assert_eq!(scope(4, 9), Some("c"));
    assert_eq!(scope(7, 2), Some("c"));
    assert_eq!(scope(7, 3), Some("d"));
    assert_eq!(scope(99, 0), Some("d"));
    assert_eq!(scope(0, 0), Some("a"), "before every expression: the first");
    assert_eq!(tag_expression_at(&[], 0, 0), None);
}
