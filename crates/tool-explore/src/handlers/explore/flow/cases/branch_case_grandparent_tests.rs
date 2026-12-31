// codechi:test zit
use super::super::branch_fixture_tests::{find, parse};
use super::branch_case_grandparent::branch_case_grandparent;

#[test]
fn the_grandparent_of_a_statement_is_its_switch_body_and_the_root_has_none() {
    let text = "switch (kind) { case 'x': run(); }";
    let tree = parse("typescript", text);
    let statement = find(tree.root_node(), "expression_statement");
    assert_eq!(
        branch_case_grandparent(statement).unwrap().kind(),
        "switch_body"
    );
    assert!(branch_case_grandparent(tree.root_node()).is_none());
}
