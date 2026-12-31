// codechi:test zit
use super::test_support::with_first;
use super::unwrap_variable_expression;

#[test]
fn a_variable_expression_unwraps_to_its_identifier() {
    with_first("f 1", "variable_expression", |node| {
        assert_eq!(unwrap_variable_expression(node).kind(), "identifier");
    });
}

#[test]
fn any_other_node_is_returned_as_is() {
    with_first("f 1", "integer_expression", |node| {
        assert_eq!(unwrap_variable_expression(node), node);
    });
}
