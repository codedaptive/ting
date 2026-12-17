// codechi:test zit
use super::branch_fixture_tests::{find, parse};
use super::*;
#[test]
fn else_arm_negates_the_condition_but_evaluating_the_condition_does_not() {
    let text = "if (ready) { run(); } else { stop(); }";
    let tree = parse("typescript", text);
    let parent = find(tree.root_node(), "if_statement");
    let yes = branch_if_guards(
        parent,
        parent.child_by_field_name("consequence").unwrap(),
        text,
        "typescript",
    );
    let no = branch_if_guards(
        parent,
        parent.child_by_field_name("alternative").unwrap(),
        text,
        "typescript",
    );
    assert!(!yes[0].negated);
    assert!(no[0].negated);
    assert!(branch_if_guards(
        parent,
        parent.child_by_field_name("condition").unwrap(),
        text,
        "typescript"
    )
    .is_empty());
}
