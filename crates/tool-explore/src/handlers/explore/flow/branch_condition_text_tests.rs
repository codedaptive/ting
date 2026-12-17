// codechi:test zit
use super::branch_fixture_tests::{find, parse};
use super::*;
#[test]
fn condition_text_unwraps_statement_parentheses_and_collapses_written_whitespace() {
    let text = "if ((a  &&\n b)) run();";
    let tree = parse("typescript", text);
    let n = find(tree.root_node(), "if_statement");
    assert_eq!(
        branch_condition_text(n.child_by_field_name("condition"), text),
        "a && b"
    );
}
