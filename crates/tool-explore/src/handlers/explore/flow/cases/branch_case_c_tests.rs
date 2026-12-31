// codechi:test zit
use super::super::branch_fixture_tests::{find, parse};
use super::branch_case_c::branch_case_c;

#[test]
fn a_c_case_body_is_guarded_by_the_switch_condition_and_the_written_value() {
    let text =
        "int f(int kind) { switch (kind) { case 1: run(); break; default: stop(); } return 0; }";
    let tree = parse("c", text);
    let case = find(tree.root_node(), "case_statement");
    let body = find(case, "expression_statement");
    assert_eq!(branch_case_c(case, body, text).unwrap().text, "kind == 1");
}

#[test]
fn a_c_case_value_is_not_a_guarded_statement() {
    let text =
        "int f(int kind) { switch (kind) { case 1: run(); break; default: stop(); } return 0; }";
    let tree = parse("c", text);
    let case = find(tree.root_node(), "case_statement");
    let value = find(case, "number_literal");
    assert!(branch_case_c(case, value, text).is_none());
}
