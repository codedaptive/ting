// codechi:test zit
use super::super::branch_fixture_tests::{find, parse};
use super::branch_case_js::branch_case_js;

#[test]
fn a_case_body_is_guarded_by_strict_equality_on_the_written_selector() {
    let text = "switch (kind) { case 'x': run(); break; default: stop(); }";
    let tree = parse("typescript", text);
    let case = find(tree.root_node(), "switch_case");
    let body = find(case, "expression_statement");
    assert_eq!(
        branch_case_js(case, body, text).unwrap().text,
        "kind === 'x'"
    );
}

#[test]
fn the_selector_value_itself_is_not_a_guarded_statement() {
    let text = "switch (kind) { case 'x': run(); break; default: stop(); }";
    let tree = parse("typescript", text);
    let case = find(tree.root_node(), "switch_case");
    let selector = find(case, "string");
    assert!(branch_case_js(case, selector, text).is_none());
}

#[test]
fn a_default_clause_is_named_by_the_switch_subject() {
    let text = "switch (kind) { case 'x': run(); break; default: stop(); }";
    let tree = parse("typescript", text);
    let default = find(tree.root_node(), "switch_default");
    let body = find(default, "expression_statement");
    assert_eq!(
        branch_case_js(default, body, text).unwrap().text,
        "kind: default"
    );
}
