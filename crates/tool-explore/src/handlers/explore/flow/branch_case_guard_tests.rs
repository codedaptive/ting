// codechi:test zit
use super::branch_fixture_tests::{find, parse};
use super::*;
#[test]
fn javascript_case_uses_strict_selector_equality() {
    let text = "switch (kind) { case 'x': run(); break; default: stop(); }";
    let tree = parse("typescript", text);
    let parent = find(tree.root_node(), "switch_case");
    let child = find(parent, "expression_statement");
    assert_eq!(
        branch_case_guard(parent, child, text, "typescript")
            .unwrap()
            .text,
        "kind === 'x'"
    );
}
