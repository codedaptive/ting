// codechi:test zit
use super::branch_fixture_tests::{find, parse};
use super::*;
#[test]
fn short_circuit_applies_to_the_right_operand_only() {
    let text = "ready || run();";
    let tree = parse("typescript", text);
    let parent = find(tree.root_node(), "binary_expression");
    let guard =
        branch_boolean_guard(parent, parent.child_by_field_name("right").unwrap(), text).unwrap();
    assert_eq!(guard.text, "ready");
    assert!(guard.negated);
    assert!(
        branch_boolean_guard(parent, parent.child_by_field_name("left").unwrap(), text).is_none()
    );
}
