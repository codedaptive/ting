// codechi:test zit
use super::super::branch_fixture_tests::{find, parse};
use super::branch_case_go::branch_case_go;

#[test]
fn a_go_case_body_is_guarded_by_the_switch_subject_and_the_written_case_value() {
    let text =
        "package p\nfunc f(kind string) {\n\tswitch kind {\n\tcase \"x\":\n\t\trun()\n\t}\n}\n";
    let tree = parse("go", text);
    let case = find(tree.root_node(), "expression_case");
    let body = find(case, "expression_statement");
    assert_eq!(
        branch_case_go(case, body, text).unwrap().text,
        "kind == \"x\""
    );
}

#[test]
fn a_go_case_value_list_is_not_a_guarded_statement() {
    let text =
        "package p\nfunc f(kind string) {\n\tswitch kind {\n\tcase \"x\":\n\t\trun()\n\t}\n}\n";
    let tree = parse("go", text);
    let case = find(tree.root_node(), "expression_case");
    let value = find(case, "expression_list");
    assert!(branch_case_go(case, value, text).is_none());
}
