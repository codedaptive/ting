// codechi:test zit
use super::branch_fixture_tests::{find, parse};
use super::*;
#[test]
fn ternary_arms_have_opposite_guard_polarity() {
    let text = "ready ? run() : stop();";
    let tree = parse("typescript", text);
    let parent = find(tree.root_node(), "ternary_expression");
    assert!(
        !branch_enclosing_guards(
            parent,
            parent.child_by_field_name("consequence").unwrap(),
            text,
            "typescript"
        )[0]
        .negated
    );
    assert!(
        branch_enclosing_guards(
            parent,
            parent.child_by_field_name("alternative").unwrap(),
            text,
            "typescript"
        )[0]
        .negated
    );
}
