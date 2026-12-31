// codechi:test zit
use super::super::branch_fixture_tests::{find, parse};
use super::branch_case_java::branch_case_java;

#[test]
fn a_java_case_group_is_guarded_by_the_parenthesised_switch_condition_and_its_labels() {
    let text = "class C { void f(String kind) { switch (kind) { case \"x\": run(); break; default: stop(); } } }";
    let tree = parse("java", text);
    let group = find(tree.root_node(), "switch_block_statement_group");
    let body = find(group, "expression_statement");
    assert_eq!(
        branch_case_java(group, body, text).unwrap().text,
        "kind == \"x\""
    );
}

#[test]
fn a_java_switch_label_is_not_a_guarded_statement() {
    let text = "class C { void f(String kind) { switch (kind) { case \"x\": run(); break; default: stop(); } } }";
    let tree = parse("java", text);
    let group = find(tree.root_node(), "switch_block_statement_group");
    let label = find(group, "switch_label");
    assert!(branch_case_java(group, label, text).is_none());
}
